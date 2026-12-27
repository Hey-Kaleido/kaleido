//! Embeds every language found in `locale/languages`, so adding one is adding a folder.
use std::{env, fs, path::{Path, PathBuf}};

fn main() {
    let folder = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../locale/languages");
    println!("cargo::rerun-if-changed={}", folder.display());
    let mut codes: Vec<_> = fs::read_dir(&folder).expect("locale/languages").filter_map(Result::ok).filter(|entry| entry.path().is_dir()).collect();
    codes.sort_by_key(fs::DirEntry::file_name);
    let packs = codes.iter().map(|entry| {
        let file = |name: &str| fs::canonicalize(entry.path().join(name)).unwrap_or_else(|_| panic!("{} needs {name}", entry.path().display()));
        let (about, commands) = (file("language.toml"), file("commands.toml"));
        format!("({:?}, include_str!({about:?}), include_str!({commands:?})),\n", entry.file_name().to_string_lossy())
    });
    let code = format!("/// Code, `language.toml` and `commands.toml` of each language.\npub(super) const PACKS: &[(&str, &str, &str)] = &[\n{}];\n", packs.collect::<String>());
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("packs.rs"), code).unwrap();
}
