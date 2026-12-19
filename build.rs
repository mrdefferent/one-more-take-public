use std::{env, fs, path::PathBuf};
fn main() {
    println!("cargo:rerun-if-changed=assets/sfx");
    let mut entries = Vec::new();
    if let Ok(dir) = fs::read_dir("assets/sfx") {
        for file in dir.flatten() {
            let path = file.path();
            if matches!(
                path.extension().and_then(|s| s.to_str()),
                Some("wav" | "ogg")
            ) && file.file_type().unwrap().is_file()
            {
                let key = path.file_stem().unwrap().to_str().unwrap();
                entries.push(format!(
                    "({key:?},include_bytes!({:?})),",
                    path.canonicalize().unwrap()
                ));
            }
        }
    }
    entries.sort();
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("sfx.rs"),
        format!("const BANK: &[(&str,&[u8])] = &[{}];", entries.join("\n")),
    )
    .unwrap();
}
