use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::{env, fs, io, thread};

use serde_json::{Value, json};

use crate::test_server::{KEY, TestServer};

const NAME: &str = "build-box";

/// A real dev-host with a fake model, called `build-box`, in a git checkout of its own. Dropping
/// this value stops the process and deletes its files.
pub struct DevHost {
    process: Child,
    directory: TemporaryDirectory,
    commit: String,
}

impl DevHost {
    /// Returns before dev-host has connected, and panics if it isn't downloaded.
    pub fn start(server: &TestServer) -> DevHost {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/dev-host/src");
        let program = source.join("main.ts");
        assert!(
            program.exists(),
            "dev-host isn't downloaded, AGENTS.md has the command"
        );

        let directory = TemporaryDirectory::create();
        let key_file = directory.0.join("api-key");
        fs::write(&key_file, KEY).unwrap();
        let checkout = directory.checkout();
        fs::create_dir(&checkout).unwrap();
        let programs = directory.programs();
        fs::create_dir(&programs).unwrap();
        let path = env::var("PATH").unwrap();
        let git =
            |arguments: &[&str]| stdout_of(isolated("git").args(arguments).current_dir(&checkout));
        git(&["init", "--initial-branch=main"]);
        git(&["config", "user.name", "test"]);
        git(&["config", "user.email", "test@localhost"]);
        git(&["commit", "--allow-empty", "--message=Start"]);
        let commit = git(&["rev-parse", "HEAD"]);

        // `checkout` is outside the repository, where a mise shim doesn't find the pinned version.
        let node = stdout_of(
            Command::new("mise")
                .args(["which", "node"])
                .current_dir(env!("CARGO_MANIFEST_DIR")),
        );
        // Linux keeps a child running when its parent dies, unless the child asks for a signal.
        let process = isolated("setpriv")
            .args(["--pdeathsig", "KILL", &node])
            .arg(program)
            .current_dir(&checkout)
            .env("PATH", format!("{}:{path}", programs.display()))
            .env("MISSION_CONTROL_URL", format!("ws://{}", server.address))
            .env("MISSION_CONTROL_API_KEY_FILE", key_file)
            .env("DEV_HOST_NAME", NAME)
            .env("DEV_HOST_LOG_LEVEL", "error")
            .env("PI_CODING_AGENT_DIR", source.join("session/fake-pi"))
            .env("PI_CODING_AGENT_SESSION_DIR", directory.0.join("sessions"))
            .env("PI_OFFLINE", "1")
            // The login shells of terminals would otherwise use the developer's home directory.
            .env("HOME", &directory.0)
            .spawn()
            .unwrap();

        DevHost {
            process,
            directory,
            commit,
        }
    }

    /// What `GET /api/hosts` answers when this is the user's only host.
    pub fn listed_as(&self, state: &str) -> Value {
        json!([{
            "name": NAME,
            "hostname": stdout_of(&mut Command::new("hostname")),
            "state": state,
            "gitStatus": {"head": "branch", "branch": "main", "commit": self.commit},
            "terminals": [],
        }])
    }

    pub fn checkout(&self) -> PathBuf {
        self.directory.checkout()
    }

    /// Makes dev-host run this shell script as `program`, instead of the machine's own.
    pub fn install(&self, program: &str, script: &str) {
        let file = self.directory.0.join(program);
        fs::write(&file, format!("#!/bin/sh\n{script}\n")).unwrap();
        // Linux doesn't run a file that is open for writing, and a child that another test started
        // could still have it open after `fs::write`.
        let mut install = Command::new("install");
        stdout_of(install.args([&file, &self.directory.programs()]));
    }
}

impl Drop for DevHost {
    fn drop(&mut self) {
        let stopped = self.process.kill().and_then(|()| self.process.wait());
        check_cleanup(stopped, "can't stop dev-host");
    }
}

struct TemporaryDirectory(PathBuf);

impl TemporaryDirectory {
    fn create() -> TemporaryDirectory {
        let name = format!("test-dev-host-{:016x}", getrandom::u64().unwrap());
        let path = env::temp_dir().join(name);
        fs::create_dir(&path).unwrap();
        TemporaryDirectory(path)
    }

    fn checkout(&self) -> PathBuf {
        self.0.join("checkout")
    }

    fn programs(&self) -> PathBuf {
        self.0.join("programs")
    }
}

impl Drop for TemporaryDirectory {
    fn drop(&mut self) {
        let deleted = fs::remove_dir_all(&self.0);
        check_cleanup(deleted, "can't delete dev-host's temporary directory");
    }
}

fn check_cleanup<T>(result: io::Result<T>, failure: &str) {
    if let Err(error) = result {
        let message = format!("{failure}: {error}");
        if thread::panicking() {
            eprintln!("{message}");
        } else {
            panic!("{message}");
        }
    }
}

fn isolated(program: &str) -> Command {
    let mut command = Command::new(program);
    // An inherited variable such as `GIT_DIR` would change what `git` does.
    command
        .env_clear()
        .env("PATH", env::var_os("PATH").unwrap());
    command
}

fn stdout_of(command: &mut Command) -> String {
    let output = command
        .output()
        .unwrap_or_else(|error| panic!("can't run {command:?}: {error}"));
    assert!(output.status.success(), "{command:?} failed: {output:?}");
    String::from_utf8(output.stdout)
        .unwrap()
        .trim_end()
        .to_owned()
}
