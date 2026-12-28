//! Embeds every voice found in `locale/voices`, so adding one is adding a file.
use std::{env, fs, path::{Path, PathBuf}};

fn main() {
    let folder = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../../locale/voices");
    println!("cargo::rerun-if-changed={}", folder.display());
    let files = fs::read_dir(&folder).expect("locale/voices").filter_map(Result::ok).map(|entry| entry.path());
    let mut packs: Vec<_> = files.filter(|path| path.extension().is_some_and(|ending| ending == "toml")).map(|path| fs::canonicalize(path).unwrap()).collect();
    packs.sort();
    let packs: String = packs.iter().map(|path| format!("include_str!({path:?}),\n")).collect();
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("packs.rs"), format!("/// Every voice, as written.\nconst PACKS: &[&str] = &[\n{packs}];\n")).unwrap();
}
