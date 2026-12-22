use std::sync::{Arc, Weak};

use diesel::dsl::sql;
use diesel::sql_types::Text;
use diesel_async::{AsyncConnection, AsyncPgConnection, RunQueryDsl};
use tokio::runtime::{Handle, RuntimeFlavor};
use tokio::sync::Mutex;

use crate::database;

// Statics are never dropped, so a strong reference here would leave the template behind.
static TEMPLATE: Mutex<Weak<OwnedDatabase>> = Mutex::const_new(Weak::new());

/// A database of its own for one test, on the server in `DATABASE_URL`.
pub struct TestDatabase {
    copy: OwnedDatabase,
    _template: Arc<OwnedDatabase>,
}

impl TestDatabase {
    /// A new database with the migrations applied. It is dropped with this value, which blocks the
    /// thread: keep the value in the test's body, not in a spawned task.
    ///
    /// Panics if the database can't be created, and on Tokio's current-thread runtime, which
    /// migrations don't support.
    pub async fn create() -> TestDatabase {
        assert_ne!(
            Handle::current().runtime_flavor(),
            RuntimeFlavor::CurrentThread,
            "a test with a database needs #[tokio::test(flavor = \"multi_thread\")]"
        );

        let template = template().await;
        let mut server = connect_to_server().await;
        let name = format!("test_{}", unique_suffix(&mut server).await);
        diesel::sql_query(format!("CREATE DATABASE {name} TEMPLATE {}", template.name))
            .execute(&mut server)
            .await
            .unwrap();

        TestDatabase {
            copy: OwnedDatabase { name },
            _template: template,
        }
    }

    /// Opens a new connection to this database. Panics if that fails.
    pub async fn connect(&self) -> AsyncPgConnection {
        AsyncPgConnection::establish(&self.copy.url())
            .await
            .unwrap()
    }
}

struct OwnedDatabase {
    name: String,
}

impl OwnedDatabase {
    fn url(&self) -> String {
        let url = server_url();
        let (server, _) = url.rsplit_once('/').unwrap();
        format!("{server}/{}", self.name)
    }
}

impl Drop for OwnedDatabase {
    fn drop(&mut self) {
        let name = &self.name;
        let result = std::thread::scope(|scope| {
            scope
                .spawn(|| {
                    tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()
                        .unwrap()
                        .block_on(async {
                            diesel::sql_query(format!("DROP DATABASE {name} WITH (FORCE)"))
                                .execute(&mut connect_to_server().await)
                                .await
                                .unwrap();
                        });
                })
                .join()
        });

        if result.is_err() {
            let message = format!("can't drop the test database {name}");
            if std::thread::panicking() {
                eprintln!("{message}");
            } else {
                panic!("{message}");
            }
        }
    }
}

async fn template() -> Arc<OwnedDatabase> {
    let mut shared = TEMPLATE.lock().await;
    if let Some(template) = shared.upgrade() {
        return template;
    }

    let mut server = connect_to_server().await;
    let name = format!("test_template_{}", unique_suffix(&mut server).await);
    diesel::sql_query(format!("CREATE DATABASE {name}"))
        .execute(&mut server)
        .await
        .unwrap();
    let template = Arc::new(OwnedDatabase { name });

    let migrated = database::connect(&template.url()).await.unwrap();
    // Postgres refuses to copy a template while a session is connected to it.
    drop(migrated);

    *shared = Arc::downgrade(&template);
    template
}

fn server_url() -> String {
    std::env::var("DATABASE_URL").expect("DATABASE_URL must point to a running Postgres server")
}

async fn connect_to_server() -> AsyncPgConnection {
    AsyncPgConnection::establish(&server_url()).await.unwrap()
}

async fn unique_suffix(server: &mut AsyncPgConnection) -> String {
    diesel::select(sql::<Text>("replace(uuidv7()::text, '-', '')"))
        .get_result(server)
        .await
        .unwrap()
}

#[cfg(test)]
mod tests {
    use diesel::sql_types::Bool;

    use super::*;

    #[tokio::test(flavor = "multi_thread")]
    async fn drops_its_database_while_a_connection_is_open() {
        let database = TestDatabase::create().await;
        let _connection = database.connect().await;
        let name = database.copy.name.clone();

        drop(database);

        let exists: bool = diesel::select(sql::<Bool>(&format!(
            "EXISTS (SELECT FROM pg_database WHERE datname = '{name}')"
        )))
        .get_result(&mut connect_to_server().await)
        .await
        .unwrap();
        assert!(!exists, "{name} still exists");
    }
}
