//! Slow light that rises from the bottom edge: a mesh of nine points, like the one of the macOS app.
use crate::palette;
use slint::{Color, Image, Rgb8Pixel, SharedPixelBuffer};

/// Small on purpose: the window stretches it, and light has no edges.
const SIZE: (u32, u32) = (96, 84);

/// The light after some seconds.
pub fn aurora(seconds: f32) -> Image {
    let sway = (seconds * 0.5).sin() * 0.12;
    let lift = (seconds * 0.38).cos() * 0.07;
    let edge = |across: f32| (curve([0.0, 0.5 + sway, 1.0], across), curve([0.62 + lift, 0.68 - lift, 0.6 - lift], across));
    let floor = |across: f32| curve([0.0, 0.5 - sway, 1.0], across);
    let lights = [faded(palette::SKY, 0.75), faded(palette::EMBER, 1.0), faded(palette::SUN, 0.8)];
    let mut pixels = SharedPixelBuffer::<Rgb8Pixel>::new(SIZE.0, SIZE.1);
    for (index, pixel) in pixels.make_mut_slice().iter_mut().enumerate() {
        let x = (index as u32 % SIZE.0) as f32 / (SIZE.0 - 1) as f32;
        let y = (index as u32 / SIZE.0) as f32 / (SIZE.1 - 1) as f32;
        let (mut across, mut depth) = (x, 0.0);
        // The mesh bends a little, so a few steps find where a pixel falls.
        for _ in 0..6 {
            let (left, top) = edge(across);
            depth = ((y - top) / (1.0 - top)).clamp(0.0, 1.0);
            across = (across + x - (left + (floor(across) - left) * depth)).clamp(0.0, 1.0);
        }
        let side = across * 2.0;
        let (from, to, part) = if side < 1.0 { (lights[0], lights[1], side) } else { (lights[1], lights[2], side - 1.0) };
        let (part, depth) = (smooth(part), smooth(depth));
        let [r, g, b] = std::array::from_fn(|channel| ((from[channel] + (to[channel] - from[channel]) * part) * depth).round() as u8);
        *pixel = Rgb8Pixel { r, g, b };
    }
    Image::from_rgb8(pixels)
}

/// A smooth line through three values, from 0 to 1.
fn curve([start, middle, end]: [f32; 3], at: f32) -> f32 {
    let bend = 2.0 * (start + end) - 4.0 * middle;
    start + (end - start - bend) * at + bend * at * at
}

fn smooth(part: f32) -> f32 {
    part * part * (3.0 - 2.0 * part)
}

/// A color over black.
fn faded(color: Color, opacity: f32) -> [f32; 3] {
    [color.red(), color.green(), color.blue()].map(|channel| f32::from(channel) * opacity)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_curve_crosses_its_three_values() {
        assert_eq!([0.0, 0.5, 1.0].map(|at| curve([0.62, 0.68, 0.6], at)).map(|value| (value * 100.0).round()), [62.0, 68.0, 60.0]);
    }

    #[test]
    fn the_light_stays_at_the_bottom() {
        let pixels = aurora(3.0).to_rgb8().unwrap();
        let row = |y: u32| pixels.as_slice()[(y * SIZE.0) as usize..][..SIZE.0 as usize].to_vec();
        assert!(row(0).iter().all(|pixel| *pixel == Rgb8Pixel::default()));
        assert_eq!(row(SIZE.1 - 1)[0], Rgb8Pixel { r: 57, g: 135, b: 191 });
    }
}
