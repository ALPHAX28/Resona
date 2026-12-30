fn main() {
    #[cfg(target_os = "windows")]
    {
        let ico_path = if std::path::Path::new("assets/resona.ico").exists() {
            "assets/resona.ico"
        } else {
            "assets/pulsemusic.ico"
        };
        if std::path::Path::new(ico_path).exists() {
            println!("cargo:rerun-if-changed={ico_path}");
            let mut res = winresource::WindowsResource::new();
            res.set_icon(ico_path);
            if let Err(err) = res.compile() {
                panic!("failed to compile Windows icon resource: {err}");
            }
        }
    }
}
