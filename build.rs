fn main() {
    println!("cargo:rerun-if-changed=assets/app.manifest");
    println!("cargo:rerun-if-changed=assets/icon.ico");

    #[cfg(windows)]
    {
        if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
            let mut res = winresource::WindowsResource::new();
            res.set_icon("assets/icon.ico");
            res.set_manifest_file("assets/app.manifest");
            res.set("ProductName", "OuterTyping");
            res.set(
                "FileDescription",
                "OuterTyping - Floating Chinese/IME Input Bar for Games",
            );
            res.set("LegalCopyright", "MIT License");
            if let Err(e) = res.compile() {
                panic!("Failed to compile Windows resources: {e}");
            }
        }
    }
}
