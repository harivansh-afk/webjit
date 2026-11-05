use std::{env, fs, path::Path};
fn main() {
    let source = Path::new("../jit");
    println!("cargo:rerun-if-changed=../jit");
    let target = std::path::PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("jit");
    if target.exists() {
        fs::remove_dir_all(&target).unwrap();
    }
    fs::create_dir_all(&target).unwrap();
    for entry in fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name();
        let name = name.to_str().unwrap();
        if entry.path().is_file()
            && (name.ends_with(".py") || matches!(name, "pyproject.toml" | "uv.lock"))
        {
            fs::copy(entry.path(), target.join(name)).unwrap();
        }
    }
}
