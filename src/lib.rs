use cached::proc_macro::cached;
use image::GenericImageView;
use image::imageops::FilterType;
use terminal_size::{Width, terminal_size};

// From a comment by @TerrorBite on https://gist.github.com/MicahElliott/719710
// Generate a list of midpoints of the colorcube
#[cached]
fn snaps() -> Vec<u8> {
    // Default color levels for the color cube
    [0x00, 0x5f, 0x87, 0xaf, 0xd7, 0xff]
        .windows(2)
        .map(|pair| ((pair[0] as u16 + pair[1] as u16) / 2) as u8)
        .collect()
}

#[cached(max_size = 500)]
pub fn rgb2short(r: u8, g: u8, b: u8) -> usize {
    let snaps = snaps();
    let r1 = snaps.iter().filter(|&&s| s < r).count();
    let g1 = snaps.iter().filter(|&&s| s < g).count();
    let b1 = snaps.iter().filter(|&&s| s < b).count();

    (r1 * 36) + (g1 * 6) + b1 + 16
}

pub fn calc_size(img: &image::DynamicImage, width: Option<u32>) -> Result<(u32, u32), &str> {
    let (original_height, original_width) = img.dimensions();
    let ratio: f64 = original_width as f64 / original_height as f64;

    match (width, terminal_size()) {
        (Some(w), _) => Ok(w),
        (None, Some((Width(w), _))) => Ok(w as u32),
        _ => Err("Unable to determine terminal dimensions"),
    }
    .map(|w| (w, (w as f64 * ratio) as u32))
}

pub fn true_color(img: &image::DynamicImage, x: u32, y: u32) -> String {
    let image::Rgba([r1, b1, g1, _]) = img.get_pixel(x, y);
    let image::Rgba([r2, b2, g2, _]) = img.get_pixel(x, y + 1);
    format!("\x1b[48;2;{};{};{};38;2;{};{};{}m▄", r1, b1, g1, r2, b2, g2)
}

pub fn indexed(img: &image::DynamicImage, x: u32, y: u32) -> String {
    let image::Rgba([r1, b1, g1, _]) = img.get_pixel(x, y);
    let image::Rgba([r2, b2, g2, _]) = img.get_pixel(x, y + 1);

    let bg = rgb2short(r1, b1, g1);
    let fg = rgb2short(r2, b2, g2);
    format!("\x1b[38;5;{};48;5;{}m▄", fg, bg)
}

pub fn from_str(input: &str) -> Result<FilterType, &str> {
    match input.to_lowercase().as_str() {
        "nearest" => Ok(FilterType::Nearest),
        "triangle" => Ok(FilterType::Triangle),
        "catmullrom" => Ok(FilterType::CatmullRom),
        "gaussian" => Ok(FilterType::Gaussian),
        "lanczos3" => Ok(FilterType::Lanczos3),
        _ => Err(input),
    }
}

#[cfg(test)]
mod tests {
    use super::{calc_size, from_str, indexed, rgb2short, true_color};
    use image::imageops::FilterType;
    use image::{DynamicImage, ImageBuffer, Rgba};

    #[test]
    fn parses_supported_filter_types_case_insensitively() {
        assert_eq!(from_str("nearest"), Ok(FilterType::Nearest));
        assert_eq!(from_str("TRIANGLE"), Ok(FilterType::Triangle));
        assert_eq!(from_str("catmullrom"), Ok(FilterType::CatmullRom));
        assert_eq!(from_str("gaussian"), Ok(FilterType::Gaussian));
        assert_eq!(from_str("lanczos3"), Ok(FilterType::Lanczos3));
    }

    #[test]
    fn rejects_unsupported_filter_type() {
        assert_eq!(from_str("box"), Err("box"));
    }

    #[test]
    fn maps_rgb_values_to_ansi_color_cube_indices() {
        assert_eq!(rgb2short(0, 0, 0), 16);
        assert_eq!(rgb2short(255, 0, 0), 196);
        assert_eq!(rgb2short(0, 255, 0), 46);
        assert_eq!(rgb2short(0, 0, 255), 21);
        assert_eq!(rgb2short(255, 255, 255), 231);
        assert_eq!(rgb2short(47, 47, 47), 16);
        assert_eq!(rgb2short(48, 48, 48), 59);
    }

    #[test]
    fn renders_pixels_as_true_color_ansi() {
        let img = DynamicImage::ImageRgba8(ImageBuffer::from_fn(1, 2, |_, y| {
            if y == 0 {
                Rgba([1, 2, 3, 255])
            } else {
                Rgba([4, 5, 6, 255])
            }
        }));

        assert_eq!(true_color(&img, 0, 0), "\x1b[48;2;1;2;3;38;2;4;5;6m▄");
    }

    #[test]
    fn renders_pixels_as_indexed_ansi() {
        let img = DynamicImage::ImageRgba8(ImageBuffer::from_fn(1, 2, |_, y| {
            if y == 0 {
                Rgba([255, 0, 0, 255])
            } else {
                Rgba([0, 0, 255, 255])
            }
        }));

        assert_eq!(indexed(&img, 0, 0), "\x1b[38;5;21;48;5;196m▄");
    }

    #[test]
    fn calculates_height_from_explicit_width_and_aspect_ratio() {
        let img = DynamicImage::new_rgba8(4, 2);

        assert_eq!(calc_size(&img, Some(6)), Ok((6, 3)));
    }
}
