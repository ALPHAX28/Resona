fn main() {
    #[cfg(target_os = "windows")]
    {
        let ico = "../assets/resona.ico";
        if std::path::Path::new(ico).exists() {
            println!("cargo:rerun-if-changed={ico}");
            let mut res = winresource::WindowsResource::new();
            res.set_icon(ico);
            if let Err(err) = res.compile() {
                panic!("failed to compile Windows icon resource: {err}");
            }
        }
    }
}
