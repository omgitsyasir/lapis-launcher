fn main() {
    #[cfg(target_os = "windows")]
    {
        let manifest_dir = match std::env::var("CARGO_MANIFEST_DIR") {
            Ok(dir) => dir,
            Err(_) => return,
        };
        let icon_path = std::path::Path::new(&manifest_dir).join("../../icons/icon.ico");
        if icon_path.exists() {
            println!("cargo:rerun-if-changed={}", icon_path.display());
            let mut rc = String::new();
            rc.push_str(&format!(
                "1 ICON \"{}\"\n",
                icon_path.display().to_string().replace('\\', "\\\\")
            ));
            if let Ok(out_dir) = std::env::var("OUT_DIR") {
                let rc_path = std::path::Path::new(&out_dir).join("lapis_icon.rc");
                if std::fs::write(&rc_path, rc).is_ok() {
                    let _ = embed_resource::compile(&rc_path, embed_resource::NONE);
                }
            }
        }
    }
}
