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
