fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    // puts the icon on the .exe itself (Windows only)
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        if let Err(e) = winresource::WindowsResource::new().set_icon("assets/icon.ico").compile() {
            println!("cargo:warning=exe icon not set: {e}");
        }
    }
}
