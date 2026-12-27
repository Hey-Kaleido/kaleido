#!/usr/bin/env python3
"""Moves the text of the interface between locale/languages and Apple's string catalogs.

build FOLDER          Writes Localizable.xcstrings and InfoPlist.xcstrings from every language.
sync CATALOG          Updates the English list with the keys of a catalog, and says what other languages lack.
"""
import json
import sys
from pathlib import Path

LANGUAGES = Path(__file__).resolve().parent.parent / "locale" / "languages"
TABLES = {"Localizable": "interface.json", "InfoPlist": "permissions.json"}


def read(code, name):
    path = LANGUAGES / code / name
    return json.loads(path.read_text()) if path.exists() else {}


def unit(value):
    return {"stringUnit": {"state": "translated", "value": value}}


def localization(value):
    if isinstance(value, dict):
        return {"variations": {"plural": {count: unit(text) for count, text in value.items()}}}
    return unit(value)


def catalog(name):
    codes = sorted(folder.name for folder in LANGUAGES.iterdir() if folder.is_dir())
    texts = {code: read(code, name) for code in codes}
    strings = {}
    for key, english in texts["en"].items():
        # A null in English marks what is the same everywhere, such as a brand.
        if english is None:
            strings[key] = {"shouldTranslate": False}
            continue
        found = {code: localization(texts[code][key]) for code in codes if texts[code].get(key) is not None}
        strings[key] = {"extractionState": "manual", "localizations": found}
    return {"sourceLanguage": "en", "strings": strings, "version": "1.0"}


def build(folder):
    for table, name in TABLES.items():
        Path(folder, f"{table}.xcstrings").write_text(json.dumps(catalog(name), ensure_ascii=False, indent=2))


def sync(path):
    entries = json.loads(Path(path).read_text())["strings"]
    english = read("en", "interface.json")
    updated = {}
    for key in sorted(entries, key=lambda key: (key.casefold(), key)):
        value = entries[key].get("localizations", {}).get("en", {}).get("stringUnit", {}).get("value", key)
        updated[key] = english[key] if key in english else value
    (LANGUAGES / "en" / "interface.json").write_text(json.dumps(updated, ensure_ascii=False, indent=2) + "\n")
    wanted = {key for key, value in updated.items() if value is not None}
    for folder in sorted(LANGUAGES.iterdir()):
        texts = read(folder.name, "interface.json")
        for key in sorted(wanted - texts.keys()):
            print(f"{folder.name} lacks: {key}")
        for key in sorted(texts.keys() - updated.keys()):
            print(f"{folder.name} no longer needs: {key}")


if __name__ == "__main__":
    if len(sys.argv) != 3 or sys.argv[1] not in ("build", "sync"):
        sys.exit(__doc__)
    {"build": build, "sync": sync}[sys.argv[1]](sys.argv[2])
