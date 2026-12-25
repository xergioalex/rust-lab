//! Opens a photo, changes it and saves it again.

use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits, Rgb, RgbImage};
use std::io::Cursor;

const LARGEST: u32 = 8000;

/// What the visitor asks for, as "width look brightness quality format".
struct Order<'t> {
    width: u32,
    look: &'t str,
    brightness: i32,
    quality: u8,
    format: &'t str,
}

fn read_order(line: &str) -> Option<Order<'_>> {
    let mut words = line.split(' ');
    Some(Order {
        width: words.next()?.parse().ok()?,
        look: words.next()?,
        brightness: words.next()?.parse().ok()?,
        quality: words.next()?.parse().ok()?,
        format: words.next()?,
    })
}

fn open(bytes: &[u8]) -> Result<DynamicImage, String> {
    let explain = |error: &dyn ToString| error.to_string();
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| explain(&e))?;
    // A small file can promise a gigantic picture, so the limit comes first.
    let mut limits = Limits::default();
    limits.max_image_width = Some(LARGEST);
    limits.max_image_height = Some(LARGEST);
    limits.max_alloc = Some(400 << 20);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().map_err(|e| explain(&e))?;
    // Cameras save "this side up" as a note. The note is lost, so obey it now.
    let turn = decoder.orientation().map_err(|e| explain(&e))?;
    let mut photo = DynamicImage::from_decoder(decoder).map_err(|e| explain(&e))?;
    photo.apply_orientation(turn);
    Ok(photo)
}

/// A landscape for those who do not want to look for a photo.
fn landscape() -> DynamicImage {
    let (width, height) = (960u32, 640u32);
    DynamicImage::ImageRgb8(RgbImage::from_fn(width, height, |x, y| {
        let (u, v) = (x as f32 / width as f32, y as f32 / height as f32);
        let sun = ((u - 0.7).powi(2) * 2.25 + (v - 0.38).powi(2)).sqrt();
        let mut color = [
            255.0 - 90.0 * v,
            150.0 + 70.0 * v,
            120.0 - 60.0 * v + 90.0 * (1.0 - v),
        ];
        if sun < 0.09 {
            color = [255.0, 244.0, 214.0];
        }
        for (i, base) in [0.52f32, 0.64, 0.78].into_iter().enumerate() {
            let k = i as f32 + 1.0;
            let ridge = base
                + 0.07 * (u * 5.0 * k + k * 1.7).sin()
                + 0.025 * (u * 17.0 * k + k).sin()
                + 0.008 * (u * 71.0 + k * 3.0).sin();
            if v > ridge {
                let shade = 1.0 - 0.28 * k;
                color = [
                    150.0 * shade + 20.0,
                    110.0 * shade + 24.0,
                    130.0 * shade + 40.0,
                ];
            }
        }
        Rgb(color.map(|c| c.clamp(0.0, 255.0) as u8))
    }))
}

fn sepia(photo: &DynamicImage) -> DynamicImage {
    let mut photo = photo.to_rgb8();
    for Rgb(pixel) in photo.pixels_mut() {
        let [r, g, b] = pixel.map(f32::from);
        let light = 0.3 * r + 0.59 * g + 0.11 * b;
        *pixel = [light * 1.08 + 12.0, light * 0.92 + 4.0, light * 0.7].map(|c| c.min(255.0) as u8);
    }
    DynamicImage::ImageRgb8(photo)
}

fn develop(input: &[u8]) -> Result<([u32; 4], Vec<u8>), String> {
    let cut = input
        .iter()
        .position(|&b| b == b'\n')
        .ok_or("I need an order")?;
    let line = std::str::from_utf8(&input[..cut]).map_err(|e| e.to_string())?;
    let order = read_order(line).ok_or("I do not understand the order")?;
    let file = &input[cut + 1..];

    let photo = if file.is_empty() {
        landscape()
    } else {
        open(file)?
    };
    let before = [photo.width(), photo.height()];
    let width = order.width.clamp(16, 2000).min(photo.width());
    let mut photo = photo.resize(width, u32::MAX, FilterType::Lanczos3);
    if order.brightness != 0 {
        photo = photo.brighten(order.brightness.clamp(-200, 200));
    }
    photo = match order.look {
        "gray" => photo.grayscale(),
        "sepia" => sepia(&photo),
        "negative" => {
            photo.invert();
            photo
        }
        "soft" => photo.fast_blur(4.0),
        _ => photo,
    };

    let mut saved = Cursor::new(Vec::new());
    match order.format {
        "png" => photo.write_to(&mut saved, ImageFormat::Png),
        "webp" => photo.write_to(&mut saved, ImageFormat::WebP),
        _ => photo
            .to_rgb8()
            .write_with_encoder(JpegEncoder::new_with_quality(
                &mut saved,
                order.quality.clamp(1, 100),
            )),
    }
    .map_err(|error| error.to_string())?;
    Ok((
        [before[0], before[1], photo.width(), photo.height()],
        saved.into_inner(),
    ))
}

/// Answers a 0, the size before and after, and the new file; or a 1 and the reason.
pub fn darkroom(input: &[u8]) -> Vec<u8> {
    match develop(input) {
        Ok((sizes, file)) => {
            let header = [0].into_iter().chain(sizes).flat_map(u32::to_le_bytes);
            header.chain(file).collect()
        }
        Err(reason) => [&1u32.to_le_bytes(), reason.as_bytes()].concat(),
    }
}

labkit::bytes_demo!(darkroom);

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(order: &str, file: &[u8]) -> Vec<u8> {
        darkroom(&[order.as_bytes(), b"\n", file].concat())
    }

    #[test]
    fn every_format_can_be_opened_again() {
        for format in ["png", "webp", "jpeg"] {
            let saved = ask(&format!("200 none 0 80 {format}"), &[]);
            assert_eq!(saved[0], 0);
            let again = ask("100 gray 0 80 png", &saved[20..]);
            assert_eq!(
                again[4..20],
                [200u32, 133, 100, 67].map(u32::to_le_bytes).concat()
            );
        }
    }

    #[test]
    fn a_small_file_cannot_ask_for_a_giant_picture() {
        let mut file = ask("16 none 0 80 png", &[])[20..].to_vec();
        // The width and height of a PNG are at positions 16 to 24, then a checksum.
        file[16..24].copy_from_slice(&[0, 0, 0xff, 0xff, 0, 0, 0xff, 0xff]);
        assert_eq!(ask("16 none 0 80 png", &file)[0], 1);
    }

    #[test]
    fn broken_files_are_errors() {
        let good = ask("64 none 0 80 jpeg", &[])[20..].to_vec();
        for bad in [&b"hello"[..], &good[..40], &[0xff; 300]] {
            assert_eq!(ask("16 none 0 80 png", bad)[0], 1);
        }
    }
}
