// Puts the app icon in the Windows executable, where Explorer, the
// taskbar and the installer shortcuts read it.
fn main() {
    println!("cargo:rerun-if-changed=assets/icon/io.github.lucaswotta.Trinect.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("assets/icon/io.github.lucaswotta.Trinect.ico")
            .compile()
            .expect("failed to embed the Windows icon");
    }
}
