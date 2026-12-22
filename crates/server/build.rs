// `embed_migrations!` alone doesn't rebuild the crate when a migration is added.
fn main() {
    println!("cargo:rerun-if-changed=migrations");
}
