//! The colors of a cover, blurred behind it, like those of the macOS app.
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

/// Pixels of the cover before the blur. Small on purpose: the window stretches them, and light has no edges.
const COVER: (usize, usize) = (19, 14);
/// Room on each side for the light to fade out.
const ROOM: usize = 14;
/// How far the light spreads, in pixels.
const SPREAD: f32 = 5.75;
const SIZE: (usize, usize) = (COVER.0 + 2 * ROOM, COVER.1 + 2 * ROOM);

type Light = [f32; 4];

/// Light of a cover that fades out before it reaches any edge. Nothing without pixels to read.
pub fn halo(cover: &Image) -> Image {
    let Some(pixels) = cover.to_rgba8_premultiplied().filter(|pixels| pixels.width() > 0 && pixels.height() > 0) else { return Image::default() };
    let mut light = SharedPixelBuffer::<Rgba8Pixel>::new(SIZE.0 as u32, SIZE.1 as u32);
    for (pixel, [r, g, b, a]) in light.make_mut_slice().iter_mut().zip(spread(&shrunk(&pixels))) {
        *pixel = Rgba8Pixel { r, g, b, a };
    }
    Image::from_rgba8_premultiplied(light)
}

/// The cover in the middle of its room, each pixel the average of what it covers.
fn shrunk(pixels: &SharedPixelBuffer<Rgba8Pixel>) -> Vec<Light> {
    let (width, height, all) = (pixels.width() as usize, pixels.height() as usize, pixels.as_slice());
    let part = |index: usize, count: usize, length: usize| { let from = index * length / count; from..((index + 1) * length / count).max(from + 1) };
    let mut light = vec![[0.0; 4]; SIZE.0 * SIZE.1];
    for y in 0..COVER.1 {
        for x in 0..COVER.0 {
            let (rows, columns) = (part(y, COVER.1, height), part(x, COVER.0, width));
            let count = (rows.len() * columns.len()) as f32;
            let sum = rows.flat_map(|row| all[row * width..][columns.clone()].iter()).fold([0.0; 4], |sum: Light, pixel| {
                [sum[0] + f32::from(pixel.r), sum[1] + f32::from(pixel.g), sum[2] + f32::from(pixel.b), sum[3] + f32::from(pixel.a)]
            });
            light[(y + ROOM) * SIZE.0 + x + ROOM] = sum.map(|channel| channel / count);
        }
    }
    light
}

/// A Gaussian blur, first across and then down, whose weight ends at zero.
fn spread(light: &[Light]) -> Vec<[u8; 4]> {
    let reach = ROOM as isize;
    let end = (-0.5 * (reach as f32 / SPREAD).powi(2)).exp();
    let weights: Vec<f32> = (-reach..=reach).map(|step| (-0.5 * (step as f32 / SPREAD).powi(2)).exp() - end).collect();
    let total: f32 = weights.iter().sum();
    let pass = |light: &[Light], across: bool| -> Vec<Light> {
        (0..light.len()).map(|index| {
            let (x, y) = ((index % SIZE.0) as isize, (index / SIZE.0) as isize);
            let mut sum = [0.0; 4];
            for (step, weight) in (-reach..=reach).zip(&weights) {
                let (x, y) = if across { (x + step, y) } else { (x, y + step) };
                if (0..SIZE.0 as isize).contains(&x) && (0..SIZE.1 as isize).contains(&y) {
                    let from = light[y as usize * SIZE.0 + x as usize];
                    sum = std::array::from_fn(|channel| sum[channel] + from[channel] * weight / total);
                }
            }
            sum
        }).collect()
    };
    pass(&pass(light, true), false).into_iter().map(|light| light.map(|channel| channel.round() as u8)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn red(width: u32, height: u32) -> Image {
        let mut pixels = SharedPixelBuffer::<Rgba8Pixel>::new(width, height);
        pixels.make_mut_slice().fill(Rgba8Pixel { r: 255, g: 0, b: 0, a: 255 });
        Image::from_rgba8(pixels)
    }

    #[test]
    fn the_light_fades_out_before_every_edge() {
        for cover in [red(300, 300), red(3, 2)] {
            let light = halo(&cover).to_rgba8_premultiplied().unwrap();
            let (width, height) = (light.width() as usize, light.height() as usize);
            let at = |x: usize, y: usize| light.as_slice()[y * width + x];
            let middle = at(width / 2, height / 2);
            assert!(middle.a > 100 && middle.r == middle.a && middle.g == 0, "{middle:?}");
            assert!((0..width).all(|x| at(x, 0).a == 0 && at(x, height - 1).a == 0));
            assert!((0..height).all(|y| at(0, y).a == 0 && at(width - 1, y).a == 0));
        }
    }

    #[test]
    fn no_cover_gives_no_light() {
        assert_eq!(halo(&Image::default()).size().width, 0);
    }
}
