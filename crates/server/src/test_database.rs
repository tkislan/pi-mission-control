use diesel::dsl::sql;
use diesel::sql_types::Text;
use diesel_async::{AsyncConnection, AsyncPgConnection, RunQueryDsl};

const TEMPLATE: &str = "test_template";

/// A database of its own for one test, on the server in `DATABASE_URL`. It is dropped with this
/// value, which blocks the thread: keep the value in the test's body, not in a spawned task, and
/// use the `multi_thread` flavor when spawned tasks open connections.
pub struct TestDatabase {
    name: String,
}

impl TestDatabase {
    /// A copy of the template database. Panics if it can't be created.
    pub async fn create() -> TestDatabase {
        let mut server = connect_to_server().await;
        let name = unique_name(&mut server).await;
        diesel::sql_query(format!("CREATE DATABASE {name} TEMPLATE {TEMPLATE}"))
            .execute(&mut server)
            .await
            .expect("can't copy the template database, which the command in AGENTS.md creates");

        TestDatabase { name }
    }

    /// A database with nothing in it. Panics if it can't be created.
    pub async fn empty() -> TestDatabase {
        let mut server = connect_to_server().await;
        let name = unique_name(&mut server).await;
        diesel::sql_query(format!("CREATE DATABASE {name}"))
            .execute(&mut server)
            .await
            .unwrap();

        TestDatabase { name }
    }

    pub fn url(&self) -> String {
        let url = server_url();
        let (server, _) = url.rsplit_once('/').unwrap();
        format!("{server}/{}", self.name)
    }

    /// Opens a new connection to this database. Panics if that fails.
    pub async fn connect(&self) -> AsyncPgConnection {
        AsyncPgConnection::establish(&self.url()).await.unwrap()
    }
}

impl Drop for TestDatabase {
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

fn server_url() -> String {
    std::env::var("DATABASE_URL").expect("DATABASE_URL must point to a running Postgres server")
}

async fn connect_to_server() -> AsyncPgConnection {
    AsyncPgConnection::establish(&server_url()).await.unwrap()
}

async fn unique_name(server: &mut AsyncPgConnection) -> String {
    let suffix: String = diesel::select(sql::<Text>("replace(uuidv7()::text, '-', '')"))
        .get_result(server)
        .await
        .unwrap();
    format!("test_{suffix}")
}

#[cfg(test)]
mod tests {
    use diesel::sql_types::Bool;

    use super::*;

    #[tokio::test]
    async fn drops_its_database_while_a_connection_is_open() {
        let database = TestDatabase::create().await;
        let _connection = database.connect().await;
        let name = database.name.clone();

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
