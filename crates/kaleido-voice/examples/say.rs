//! Saves a sentence with every speaker of an installed voice, to listen to it before it is published:
//! `cargo run --release -p kaleido-voice --example say -- <voices folder> <voice> <language> <output folder> "<text>" [helper]`
use kaleido_application::VoiceMaker;
use kaleido_voice::{NaturalVoice, all_packs};
use std::{error::Error, fs, path::Path, time::Instant};

fn main() -> Result<(), Box<dyn Error>> {
    let words: Vec<_> = std::env::args().skip(1).collect();
    let [folder, id, language, output, text, helper @ ..] = &words[..] else { return Err("five words are needed; see the top of this file".into()) };
    let voice = NaturalVoice::new(id, folder).ok_or("no voice has that name")?.with_helper(helper.first().map(Into::into));
    let pack = all_packs().iter().find(|pack| pack.id == *id).ok_or("no voice has that name")?;
    fs::create_dir_all(output)?;
    for speaker in &pack.voices {
        let start = Instant::now();
        let samples = voice.say(text, language, speaker, 1.0).map_err(|error| format!("{error:?}"))?;
        let seconds = samples.len() as f32 / pack.sample_rate as f32;
        println!("{speaker}: {seconds:.1} s of sound in {:.1} s", start.elapsed().as_secs_f32());
        fs::write(Path::new(output).join(format!("{speaker}.wav")), wave(&samples, pack.sample_rate))?;
    }
    Ok(())
}

/// Mono, 16 bits.
fn wave(samples: &[f32], rate: u32) -> Vec<u8> {
    let size = samples.len() as u32 * 2;
    let mut file = Vec::with_capacity(44 + size as usize);
    file.extend(b"RIFF");
    file.extend((36 + size).to_le_bytes());
    file.extend(b"WAVEfmt ");
    file.extend(16u32.to_le_bytes());
    file.extend([1u16, 1].into_iter().flat_map(u16::to_le_bytes));
    file.extend([rate, rate * 2].into_iter().flat_map(u32::to_le_bytes));
    file.extend([2u16, 16].into_iter().flat_map(u16::to_le_bytes));
    file.extend(b"data");
    file.extend(size.to_le_bytes());
    file.extend(samples.iter().flat_map(|sample| ((sample * f32::from(i16::MAX)) as i16).to_le_bytes()));
    file
}
