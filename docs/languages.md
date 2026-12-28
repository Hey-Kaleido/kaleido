# Languages and voices

A language is a folder of data. Nothing about it is written in Rust or Swift, so Windows and Linux get the same languages without extra work.

```mermaid
flowchart LR
  repo[kaleido-languages] -->|sync-languages.sh| locale[locale/]
  locale -->|commands.toml| grammar[One grammar in kaleido-domain]
  locale -->|interface.json, permissions.json| strings[strings.py]
  locale -->|interface.json, desktop.json| desktop[apps/desktop/build.rs]
  locale -->|voices/*.toml| voice[kaleido-voice]
  strings --> mac[Texts of the macOS app]
  code[English texts in Swift] -->|sync-strings.sh| locale
```

## How a sentence is read

1. Requests for the computer, such as "open Spotify", are looked up in every language at once.
2. Reminders, events and timers need a grammar for time. Each language scores the sentence by its most common words, and the best one reads it first.
3. If it finds nothing, the next one tries. Ties go to the lower `rank`.

People can mix languages, and the language of the app does not limit what they can write.

## What a language can change without code

- Any phrase, number, unit, day, month or part of the day.
- The order of dates, with patterns such as `{day} de {month}`.
- How minutes join the hour: "half past four", "cuatro y media", "cinq heures moins le quart".
- Letters that join the next word with an apostrophe, as in "l'heure".

Languages that write without spaces, or from right to left, need work in the grammar or the interface first.

## A language with only its interface

Leave out `commands.toml` and `examples.toml`. Kaleido shows its texts in that language, Settings says in which ones requests can be written, and the examples on screen stay in English so that they work. Adding them later is all it takes to understand it.

## Voices

Kaleido listens with the model of the system, in the languages set on the Mac. It speaks with the voices of the system, or with a natural voice described in `locale/voices`. The app picks the first installed voice that speaks the language of the answer, by its `rank`.

A voice says who speaks in `voices`, and what people see for each one in `names`. With `reacts = true` it can laugh and sigh: the model writes 😂 or 😮‍💨, and each engine performs it its own way (`reactions.rs`). Supertonic 3 receives reaction tags only in English, Japanese and Korean, where it has training data for them. In other languages the reactions are removed. Qwen3 receives performance instructions for reactions; VoxCPM2 receives its own reaction markers. A voice with `is_retired = true` is offered only to who already has it.

Each voice names its `engine`. `supertonic` runs everywhere, inside the app. `qwen3` and `voxcpm2` are large and only for Macs with Apple silicon: a program next to the app, `apps/macos/VoiceEngine`, speaks with them through [MLX](https://github.com/Blaizzy/mlx-audio-swift) and closes after 90 seconds of silence. They ask for `styles`, how each speaker sounds; VoxCPM2 also needs `samples`, because it invents a speaker from its description and then imitates that first recording.

## Drafts

Settings says when a language has `draft = true`, which means that nobody who speaks it has reviewed it. Legal texts exist only in English and Spanish; other languages show the English ones.
