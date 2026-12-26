use std::path::Path;

use protocol::{HostNotification, HostResponse, ServerNotification, ServerRequest};
use schemars::generate::SchemaSettings;

fn main() -> std::io::Result<()> {
    let generator = || SchemaSettings::default().for_serialize().into_generator();

    for (file, schema) in [
        (
            "host-notification.schema.json",
            generator().into_root_schema_for::<HostNotification>(),
        ),
        (
            "server-notification.schema.json",
            generator().into_root_schema_for::<ServerNotification>(),
        ),
        (
            "server-request.schema.json",
            generator().into_root_schema_for::<ServerRequest>(),
        ),
        (
            "host-response.schema.json",
            generator().into_root_schema_for::<HostResponse>(),
        ),
    ] {
        let json = serde_json::to_string_pretty(&schema)?;
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
        std::fs::write(path, json + "\n")?;
    }
    Ok(())
}
