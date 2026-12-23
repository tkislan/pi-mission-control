fn main() {
    // `option_asset!` doesn't tell Cargo about its file, so an app built before `mise run css` would stay unstyled.
    println!("cargo::rerun-if-changed=assets/tailwind.css");
}
