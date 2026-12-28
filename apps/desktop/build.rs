//! Turns the shared tokens and languages into code, then compiles the interface.
use serde_json::{Map, Value};
use std::{collections::HashMap, env, fmt::Write, fs, path::{Path, PathBuf}};

fn main() {
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../..").canonicalize().unwrap();
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let tokens = root.join("design/tokens.json");
    println!("cargo::rerun-if-changed={}", tokens.display());
    let tokens: Value = serde_json::from_str(&fs::read_to_string(tokens).unwrap()).unwrap();
    fs::write(out.join("tokens.slint"), slint_tokens(&tokens)).unwrap();
    fs::write(out.join("motion.rs"), springs(&tokens)).unwrap();
    fs::write(out.join("palette.rs"), palette(&tokens)).unwrap();
    let languages = Languages::read(&root.join("locale/languages"));
    fs::write(out.join("languages.rs"), languages.code(&out)).unwrap();
    languages.write_catalogs(&out.join("catalogs"));
    let icons = root.join("apps/desktop/ui/icons");
    println!("cargo::rerun-if-changed={}", icons.display());
    fs::write(out.join("icons.slint"), slint_icons(&icons)).unwrap();
    let config = slint_build::CompilerConfiguration::new()
        .with_style("fluent-dark".into())
        .with_library_paths(HashMap::from([("tokens".into(), out.join("tokens.slint")), ("icons".into(), out.join("icons.slint"))]))
        .with_bundled_translations(out.join("catalogs"))
        .with_default_translation_context(slint_build::DefaultTranslationContext::None);
    slint_build::compile_with_config("ui/app.slint", config).unwrap();
}

/// Colors and sizes, for the interface.
fn slint_tokens(tokens: &Value) -> String {
    let mut text = String::from("export global Tokens {\n");
    for (name, color) in tokens["color"].as_object().unwrap() {
        let color = color.as_str().unwrap();
        if color.starts_with('#') || color.starts_with("rgba(") {
            writeln!(text, "    out property <color> {name}: {color};").unwrap();
        }
    }
    for (name, color) in tokens["theme"].as_object().unwrap() {
        writeln!(text, "    out property <color> {name}: {};", color.as_str().unwrap()).unwrap();
    }
    for (name, size) in tokens["size"].as_object().unwrap() {
        writeln!(text, "    out property <length> {name}: {size}px;").unwrap();
    }
    text + "}\n"
}

/// Brand and theme colors, for the code.
fn palette(tokens: &Value) -> String {
    let mut text = String::new();
    for (name, color) in tokens["color"].as_object().unwrap().iter().chain(tokens["theme"].as_object().unwrap()) {
        if let Some(digits) = color.as_str().unwrap().strip_prefix('#') {
            writeln!(text, "/// Shared color.\n#[allow(dead_code)]\npub const {}: slint::Color = slint::Color::from_argb_encoded(0xFF{digits});", name.to_uppercase()).unwrap();
        }
    }
    text
}

/// Springs and sizes, for the code that moves the island.
fn springs(tokens: &Value) -> String {
    let mut text = String::new();
    for name in ["expand", "collapse", "peek", "swell", "settle"] {
        let motion = &tokens["motion"][name];
        let (response, damping) = (motion["response"].as_f64().unwrap(), motion["damping"].as_f64().unwrap());
        writeln!(text, "/// Shared spring.\npub const {}: Feel = Feel {{ response: {response:?}, damping: {damping:?} }};", name.to_uppercase()).unwrap();
    }
    for (name, constant) in [("islandWidth", "ISLAND_WIDTH"), ("collapsedMinWidth", "CLOSED_WIDTH"), ("islandRadius", "OPEN_RADIUS"), ("collapsedRadius", "CLOSED_RADIUS"), ("shoulder", "SHOULDER")] {
        writeln!(text, "/// Shared size.\npub const {constant}: f64 = {:?};", tokens["size"][name].as_f64().unwrap()).unwrap();
    }
    text
}

/// One name and one picture for each file of the icons folder.
fn slint_icons(folder: &Path) -> String {
    let mut names: Vec<_> = fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path()).filter(|path| path.extension().is_some_and(|kind| kind == "svg")).collect();
    names.sort();
    let name = |path: &Path| path.file_stem().unwrap().to_str().unwrap().to_owned();
    let mut text = String::from("export enum Glyph { none");
    names.iter().for_each(|path| write!(text, ", {}", name(path)).unwrap());
    text += " }\nexport global Icons {\n    pure public function picture(glyph: Glyph) -> image {\n";
    names.iter().for_each(|path| writeln!(text, "        if (glyph == Glyph.{}) {{ return @image-url({:?}); }}", name(path), path.to_str().unwrap()).unwrap());
    text + "        return @image-url(\"\");\n    }\n}\n"
}

/// Every translated interface, by language code.
struct Languages(Vec<(String, Map<String, Value>)>);

impl Languages {
    /// The texts of the island, and the ones only this app says when the language has them.
    fn read(folder: &Path) -> Self {
        println!("cargo::rerun-if-changed={}", folder.display());
        let mut found = Vec::new();
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let mut texts = Map::new();
            for file in ["interface.json", "desktop.json"].map(|name| path.join(name)).into_iter().filter(|file| file.exists()) {
                println!("cargo::rerun-if-changed={}", file.display());
                texts.extend(serde_json::from_str::<Map<String, Value>>(&fs::read_to_string(file).unwrap()).unwrap());
            }
            if !texts.is_empty() {
                found.push((path.file_name().unwrap().to_str().unwrap().to_owned(), texts));
            }
        }
        found.sort_by(|one, other| one.0.cmp(&other.0));
        Self(found)
    }

    /// The same texts for the code.
    fn code(&self, out: &Path) -> String {
        let mut text = String::from("const LANGUAGES: &[(&str, &str)] = &[\n");
        for (code, texts) in &self.0 {
            let file = out.join(format!("{code}.json"));
            fs::write(&file, serde_json::to_string(texts).unwrap()).unwrap();
            writeln!(text, "    ({code:?}, include_str!({:?})),", file.to_str().unwrap()).unwrap();
        }
        text + "];\n"
    }

    /// The same texts for the interface, in the format its compiler reads.
    fn write_catalogs(&self, folder: &Path) {
        for (code, texts) in &self.0 {
            let place = folder.join(code).join("LC_MESSAGES");
            fs::create_dir_all(&place).unwrap();
            let mut text = String::from("msgid \"\"\nmsgstr \"\"\n\"Content-Type: text/plain; charset=UTF-8\\n\"\n");
            // Texts that change with a number are filled in by the code.
            for (english, translated) in texts.iter().filter_map(|(english, translated)| Some((english, translated.as_str()?))) {
                write!(text, "\nmsgid {}\nmsgstr {}\n", quoted(english), quoted(translated)).unwrap();
            }
            fs::write(place.join("kaleido-desktop.po"), text).unwrap();
        }
    }
}

/// A text as a line of a catalog, with gaps written the way of the interface.
fn quoted(text: &str) -> String {
    let mut text = text.replace('{', "{{").replace('}', "}}");
    for (index, mark) in (1..=4).flat_map(|index| ["@", "lld", "u"].map(|mark| (index, mark))) {
        text = text.replace(&format!("%{index}${mark}"), &format!("{{{}}}", index - 1));
    }
    let text = ["%@", "%lld", "%u"].iter().fold(text, |text, mark| text.replace(mark, "{}"));
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n"))
}
