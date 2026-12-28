//! Every language must understand its own sentences and be complete.
use kaleido_domain::{interpret, languages};
use serde::Deserialize;
use serde_json::Value;
use std::{collections::{BTreeMap, HashMap}, fs, path::PathBuf};

#[derive(Deserialize)]
struct Examples {
    example: Vec<Example>,
}

#[derive(Deserialize)]
struct Example {
    say: String,
    does: String,
}

fn read(code: &str, name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../locale/languages").join(code).join(name);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn examples(code: &str) -> Vec<Example> {
    let text = read(code, "examples.toml");
    toml::from_str::<Examples>(&text).unwrap_or_else(|error| panic!("{code}/examples.toml: {error}")).example
}

/// Names of commands and tools, without what they carry.
fn kind(does: &str) -> String {
    let name = does.split([' ', '(']).next().unwrap_or_default();
    match does.split_once("tool: ") {
        Some((_, tool)) => format!("{name} {}", tool.split(' ').next().unwrap_or_default()),
        None => name.into(),
    }
}

#[test]
fn every_language_understands_its_examples() {
    let now = "2026-12-25T15:00:00+00:00[UTC]".parse().unwrap();
    let mut wrong = Vec::new();
    for language in languages().into_iter().filter(|language| language.has_commands) {
        for Example { say, does } in examples(&language.code) {
            let understood = format!("{:?}", interpret(&say, &now));
            if understood != does {
                wrong.push(format!("{}: {say}\n  expected {does}\n  got      {understood}", language.code));
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn every_language_covers_the_same_commands() {
    let covered: HashMap<_, Vec<_>> = languages()
        .into_iter()
        .filter(|language| language.has_commands)
        .map(|language| {
            let kinds = examples(&language.code).iter().map(|example| kind(&example.does)).collect();
            (language.code, kinds)
        })
        .collect();
    for (code, kinds) in &covered {
        assert!(!kinds.iter().any(|kind| kind == "Unknown" || kind == "Incomplete"), "{code} has an example that does nothing");
        let missing: Vec<_> = covered["en"].iter().filter(|kind| !kinds.contains(kind)).collect();
        assert!(missing.is_empty(), "{code} has no example of {missing:?}");
    }
}

/// What the app fills in, such as "%@" or "%2$@", in the order it is given.
fn blanks(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for piece in text.replace("%%", "").split('%').skip(1) {
        let (order, rest) = piece.split_once('$').filter(|(order, _)| order.parse::<usize>().is_ok()).unwrap_or(("", piece));
        // Any other percent sign is only text.
        if let Some(kind) = ["@", "lld", "u"].into_iter().find(|kind| rest.starts_with(kind)) {
            let order = order.parse().unwrap_or(found.len() + 1);
            found.push(format!("{order} {kind}"));
        }
    }
    found.sort();
    found
}

fn texts(value: &Value) -> Vec<&str> {
    value.as_object().map_or_else(|| value.as_str().into_iter().collect(), |counts| counts.values().filter_map(Value::as_str).collect())
}

#[test]
fn every_language_translates_the_whole_interface() {
    let mut wrong = Vec::new();
    for name in ["interface.json", "permissions.json"] {
        let load = |code: &str| serde_json::from_str::<BTreeMap<String, Value>>(&read(code, name)).unwrap_or_else(|error| panic!("{code}/{name}: {error}"));
        let english = load("en");
        for language in languages().into_iter().filter(|language| language.code != "en") {
            let translated = load(&language.code);
            wrong.extend(translated.keys().filter(|key| !english.contains_key(*key)).map(|key| format!("{}/{name} has an unknown text: {key}", language.code)));
            // A null in English marks what is the same everywhere.
            for (key, original) in english.iter().filter(|(_, original)| !original.is_null()) {
                let found = translated.get(key).map(texts).unwrap_or_default();
                if found.is_empty() || found.iter().any(|text| text.trim().is_empty()) {
                    wrong.push(format!("{}/{name} lacks: {key}", language.code));
                } else if found.iter().any(|text| blanks(text) != blanks(texts(original)[0])) {
                    wrong.push(format!("{}/{name} fills other blanks than English in: {key}", language.code));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn spanish_and_english_come_first() {
    let codes: Vec<_> = languages().into_iter().map(|language| language.code).collect();
    assert_eq!(codes[..2], ["es", "en"]);
}
