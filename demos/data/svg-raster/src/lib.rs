//! Paints an SVG drawing without a browser.

use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{Options, Resolvers, Tree};

const LARGEST: u32 = 1200;

fn paint(input: &str) -> Result<Pixmap, String> {
    let (width, svg) = input
        .split_once('\n')
        .ok_or("I need a width and a drawing")?;
    let width: u32 = width.parse().map_err(|_| "The width is not a number")?;
    let tree = Tree::from_str(svg, &Options::default(), &Resolvers::default())
        .map_err(|error| error.to_string())?;

    let size = tree.size();
    let scale = width.clamp(1, LARGEST) as f32 / size.width();
    let height = (size.height() * scale).round() as u32;
    if height > LARGEST * 2 {
        return Err("The drawing is too tall".to_string());
    }
    let mut picture = Pixmap::new(width.clamp(1, LARGEST), height.max(1)).ok_or("No memory")?;
    resvg::render(
        &tree,
        Transform::from_scale(scale, scale),
        &mut picture.as_mut(),
    );
    Ok(picture)
}

/// Answers three numbers of 32 bits (0 and the size) and then the pixels, or a
/// 1 and then the reason.
pub fn raster(input: &str) -> Vec<u8> {
    match paint(input) {
        Ok(picture) => {
            let header = [0, picture.width(), picture.height()];
            let mut answer: Vec<u8> = header.into_iter().flat_map(u32::to_le_bytes).collect();
            answer.extend(picture.take_demultiplied());
            answer
        }
        Err(reason) => [&1u32.to_le_bytes(), reason.as_bytes()].concat(),
    }
}

labkit::bytes_demo!(|input: &[u8]| raster(&String::from_utf8_lossy(input)));

#[cfg(test)]
mod tests {
    use super::*;

    const RED: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="2" height="1"><rect width="2" height="1" fill="red"/></svg>"#;

    #[test]
    fn paints_red_pixels() {
        let answer = raster(&format!("4\n{RED}"));
        assert_eq!(answer[4..12], [4, 0, 0, 0, 2, 0, 0, 0]);
        assert!(
            answer[12..]
                .chunks(4)
                .all(|pixel| pixel == [255, 0, 0, 255])
        );
    }

    #[test]
    fn a_broken_or_huge_drawing_is_an_error() {
        let tall = r#"<svg xmlns="http://www.w3.org/2000/svg" width="1" height="90000"/>"#;
        for bad in ["4\n<svg", "4\nhello", "x\n<svg/>", &format!("900\n{tall}")] {
            assert_eq!(raster(bad)[0], 1, "{bad}");
        }
    }
}
