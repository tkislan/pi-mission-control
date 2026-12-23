use protocol::HostNotification;

fn main() -> Result<(), serde_json::Error> {
    let schema = schemars::schema_for!(HostNotification);
    println!("{}", serde_json::to_string_pretty(&schema)?);
    Ok(())
}
