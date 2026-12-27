//! Turns a text into sound with the four networks of the model.
use crate::SAMPLE_RATE;
use kaleido_application::VoiceError;
use rten::{Model, ValueOrView};
use rten_tensor::{Tensor, prelude::*};
use serde_json::Value;
use std::{f32::consts::TAU, fs, path::Path};
use unicode_normalization::UnicodeNormalization;

/// More steps sound cleaner and take longer.
const STEPS: usize = 8;
/// Samples in each step of the sound the model draws.
const FRAME: usize = 512 * 6;
const CHANNELS: usize = 24 * 6;
/// The model rushes and stumbles beyond this.
const LONGEST: usize = 300;
/// The model's own pace is a little slow.
const PACE: f32 = 1.05;

type Inputs<'a> = Vec<(&'static str, ValueOrView<'a>)>;

pub(crate) fn say(folder: &Path, text: &str, language: &str, voice: &str, speed: f32) -> Result<Vec<f32>, VoiceError> {
    let text = prepare(text);
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let json = |name: String| fs::read(folder.join(name)).ok().and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok()).ok_or(VoiceError::Damaged);
    let letters = json("onnx/unicode_indexer.json".into())?;
    let style = json(format!("voice_styles/{voice}.json"))?;
    let ids: Vec<i32> = format!("<{language}>{text}</{language}>").chars().map(|letter| id(&letters, letter)).collect();
    let count = ids.len();
    let ids = Tensor::from_data(&[1, count], ids);
    let mask = Tensor::<f32>::full(&[1, 1, count], 1.0);
    let (tone, rhythm) = (tensor(&style["style_ttl"])?, tensor(&style["style_dp"])?);

    let network = |name: &str| Model::load_file(folder.join("onnx").join(name)).map_err(|_| VoiceError::Damaged);
    let inputs = vec![("text_ids", ids.view().into()), ("style_dp", rhythm.view().into()), ("text_mask", mask.view().into())];
    let seconds = run(&network("duration_predictor.onnx")?, inputs, "duration")?.iter().next().copied().unwrap_or_default();
    let samples = (seconds / (PACE * speed.clamp(0.5, 2.0)) * SAMPLE_RATE as f32) as usize;
    if samples == 0 {
        return Ok(Vec::new());
    }
    let inputs = vec![("text_ids", ids.view().into()), ("style_ttl", tone.view().into()), ("text_mask", mask.view().into())];
    let meaning = run(&network("text_encoder.onnx")?, inputs, "text_emb")?;

    let frames = samples.div_ceil(FRAME);
    let mut sketch = Tensor::from_data(&[1, CHANNELS, frames], noise(CHANNELS * frames));
    let room = Tensor::<f32>::full(&[1, 1, frames], 1.0);
    let total = Tensor::from_data(&[1], vec![STEPS as f32]);
    let painter = network("vector_estimator.onnx")?;
    for step in 0..STEPS {
        let step = Tensor::from_data(&[1], vec![step as f32]);
        let inputs = vec![
            ("noisy_latent", sketch.view().into()), ("text_emb", meaning.view().into()), ("style_ttl", tone.view().into()),
            ("latent_mask", room.view().into()), ("text_mask", mask.view().into()), ("current_step", step.view().into()),
            ("total_step", total.view().into()),
        ];
        sketch = run(&painter, inputs, "denoised_latent")?;
    }
    let sound = run(&network("vocoder.onnx")?, vec![("latent", sketch.view().into())], "wav_tts")?;
    Ok(sound.iter().take(samples).map(|sample| sample.clamp(-1.0, 1.0)).collect())
}

fn run(model: &Model, inputs: Inputs, output: &str) -> Result<Tensor<f32>, VoiceError> {
    let failed = |_| VoiceError::Damaged;
    let inputs = inputs.into_iter().map(|(name, value)| Ok((model.node_id(name).map_err(failed)?, value))).collect::<Result<Vec<_>, _>>()?;
    let mut values = model.run(inputs, &[model.node_id(output).map_err(failed)?], None).map_err(failed)?;
    values.pop().and_then(|value| value.try_into().ok()).ok_or(VoiceError::Damaged)
}

/// The number the model gives to a letter; letters it does not know are skipped by it.
fn id(letters: &Value, letter: char) -> i32 {
    letters.get(letter as usize).and_then(Value::as_i64).and_then(|id| i32::try_from(id).ok()).unwrap_or(-1)
}

fn tensor(value: &Value) -> Result<Tensor<f32>, VoiceError> {
    fn flatten(value: &Value, output: &mut Vec<f32>) {
        match value {
            Value::Array(items) => items.iter().for_each(|item| flatten(item, output)),
            item => output.extend(item.as_f64().map(|number| number as f32)),
        }
    }
    let shape: Vec<usize> = value["dims"].as_array().into_iter().flatten().filter_map(Value::as_u64).map(|size| size as usize).collect();
    let mut data = Vec::new();
    flatten(&value["data"], &mut data);
    Tensor::try_from_data(shape.as_slice(), data).map_err(|_| VoiceError::Damaged)
}

/// Bell-shaped noise, from which the sound is drawn.
fn noise(count: usize) -> Vec<f32> {
    let mut random = fastrand::Rng::new();
    let mut next = || (-2.0 * random.f32().max(f32::MIN_POSITIVE).ln()).sqrt() * (TAU * random.f32()).cos();
    (0..count).map(|_| next()).collect()
}

/// Leaves only what can be read aloud, with the accents apart as the model expects.
fn prepare(text: &str) -> String {
    let plain: String = text.chars().take(LONGEST).map(|letter| match letter {
        '–' | '—' | '‑' => '-',
        '“' | '”' | '«' | '»' => '"',
        '‘' | '’' | '´' | '`' => '\'',
        '…' => '.',
        '%' | '¿' | '¡' | '$' | '€' | '&' | '+' | '=' => letter,
        letter if letter.is_alphanumeric() || ".,;:!?'\"-()".contains(letter) => letter,
        _ => ' ',
    }).collect();
    let mut text: String = plain.split_whitespace().collect::<Vec<_>>().join(" ").nfkd().collect();
    if !text.is_empty() && !text.ends_with(['.', '!', '?', ',', ';', ':']) {
        text.push('.');
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_left_readable() {
        assert_eq!(prepare("  Listo \u{1F600} </es>  «ya»"), "Listo es \"ya\".");
        assert_eq!(prepare("Mañana"), "Man\u{303}ana.");
        assert_eq!(prepare("\u{1F600}"), "");
        assert!(prepare(&"a ".repeat(900)).chars().count() <= LONGEST + 1);
    }

    #[test]
    fn noise_is_centered_and_finite() {
        let noise = noise(20_000);
        let mean = noise.iter().sum::<f32>() / noise.len() as f32;
        assert!(noise.iter().all(|value| value.is_finite()) && mean.abs() < 0.05);
    }
}
