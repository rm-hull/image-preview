use cached::proc_macro::cached;
use image::GenericImageView;
use image::imageops::FilterType;
use std::io::{self, Write};
use terminal_size::{Width, terminal_size};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fit {
    Contain,
    Cover,
}

// Midpoints of the default color cube levels, from a comment by @TerrorBite on
// https://gist.github.com/MicahElliott/719710
const SNAPS: [u8; 5] = [0x2f, 0x73, 0x9b, 0xc3, 0xeb];

#[cached(max_size = 500)]
pub fn rgb2short(r: u8, g: u8, b: u8) -> usize {
    let r1 = SNAPS.iter().filter(|&&s| s < r).count();
    let g1 = SNAPS.iter().filter(|&&s| s < g).count();
    let b1 = SNAPS.iter().filter(|&&s| s < b).count();

    (r1 * 36) + (g1 * 6) + b1 + 16
}

pub fn calc_size(
    img: &image::DynamicImage,
    width: Option<u32>,
    height: Option<u32>,
    fit: Fit,
) -> Result<(u32, u32), &str> {
    let (original_width, original_height) = img.dimensions();
    let width = match width {
        Some(width) => width,
        None => terminal_size()
            .map(|(Width(width), _)| width as u32)
            .ok_or("Unable to determine terminal dimensions")?,
    };
    if width == 0 || height == Some(0) {
        return Err("Image dimensions must be greater than zero");
    }

    let height = height
        .map(|height| height.checked_mul(2).ok_or("Height limit is too large"))
        .transpose()?;

    match (height, fit) {
        (Some(height), Fit::Cover) => Ok((width, height)),
        (Some(height), Fit::Contain) => {
            let scale =
                (width as f64 / original_width as f64).min(height as f64 / original_height as f64);
            Ok((
                ((original_width as f64 * scale) as u32).clamp(1, width),
                ((original_height as f64 * scale) as u32).clamp(1, height),
            ))
        }
        (None, _) => {
            let height = (width as f64 * original_height as f64 / original_width as f64) as u32;
            Ok((width, height.max(1)))
        }
    }
}

pub fn resize_image(
    img: &image::DynamicImage,
    width: Option<u32>,
    height: Option<u32>,
    fit: Fit,
    filter: FilterType,
) -> Result<image::DynamicImage, &str> {
    let has_height_bound = height.is_some();
    let (width, height) = calc_size(img, width, height, fit)?;
    if fit == Fit::Cover && has_height_bound {
        Ok(img.resize_to_fill(width, height, filter))
    } else {
        Ok(img.resize(width, height, filter))
    }
}

pub fn true_color<W: Write>(
    img: &image::DynamicImage,
    x: u32,
    y: u32,
    output: &mut W,
) -> io::Result<()> {
    let image::Rgba([r1, g1, b1, _]) = img.get_pixel(x, y);
    let image::Rgba([r2, g2, b2, _]) = img.get_pixel(x, y + 1);
    write!(
        output,
        "\x1b[48;2;{};{};{};38;2;{};{};{}m▄",
        r1, g1, b1, r2, g2, b2
    )
}

pub fn indexed<W: Write>(
    img: &image::DynamicImage,
    x: u32,
    y: u32,
    output: &mut W,
) -> io::Result<()> {
    let image::Rgba([r1, g1, b1, _]) = img.get_pixel(x, y);
    let image::Rgba([r2, g2, b2, _]) = img.get_pixel(x, y + 1);

    let bg = rgb2short(r1, g1, b1);
    let fg = rgb2short(r2, g2, b2);
    write!(output, "\x1b[38;5;{};48;5;{}m▄", fg, bg)
}

pub fn parse_filter_type(input: &str) -> Result<FilterType, &str> {
    match input {
        value if value.eq_ignore_ascii_case("nearest") => Ok(FilterType::Nearest),
        value if value.eq_ignore_ascii_case("triangle") => Ok(FilterType::Triangle),
        value if value.eq_ignore_ascii_case("catmullrom") => Ok(FilterType::CatmullRom),
        value if value.eq_ignore_ascii_case("gaussian") => Ok(FilterType::Gaussian),
        value if value.eq_ignore_ascii_case("lanczos3") => Ok(FilterType::Lanczos3),
        _ => Err(input),
    }
}

pub fn fit_from_str(input: &str) -> Result<Fit, &str> {
    match input {
        value if value.eq_ignore_ascii_case("contain") => Ok(Fit::Contain),
        value if value.eq_ignore_ascii_case("cover") => Ok(Fit::Cover),
        _ => Err(input),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Fit, calc_size, fit_from_str, indexed, parse_filter_type, resize_image, rgb2short,
        true_color,
    };
    use image::imageops::FilterType;
    use image::{DynamicImage, GenericImageView, ImageBuffer, Rgba};

    #[test]
    fn parses_supported_filter_types_case_insensitively() {
        assert_eq!(parse_filter_type("nearest"), Ok(FilterType::Nearest));
        assert_eq!(parse_filter_type("TRIANGLE"), Ok(FilterType::Triangle));
        assert_eq!(parse_filter_type("catmullrom"), Ok(FilterType::CatmullRom));
        assert_eq!(parse_filter_type("gaussian"), Ok(FilterType::Gaussian));
        assert_eq!(parse_filter_type("lanczos3"), Ok(FilterType::Lanczos3));
    }

    #[test]
    fn rejects_unsupported_filter_type() {
        assert_eq!(parse_filter_type("box"), Err("box"));
    }

    #[test]
    fn parses_supported_fit_modes_case_insensitively() {
        assert_eq!(fit_from_str("contain"), Ok(Fit::Contain));
        assert_eq!(fit_from_str("COVER"), Ok(Fit::Cover));
    }

    #[test]
    fn rejects_unsupported_fit_mode() {
        assert_eq!(fit_from_str("stretch"), Err("stretch"));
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

        let mut output = Vec::new();
        true_color(&img, 0, 0, &mut output).unwrap();

        assert_eq!(
            output.as_slice(),
            b"\x1b[48;2;1;2;3;38;2;4;5;6m\xe2\x96\x84"
        );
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

        let mut output = Vec::new();
        indexed(&img, 0, 0, &mut output).unwrap();

        assert_eq!(output.as_slice(), b"\x1b[38;5;21;48;5;196m\xe2\x96\x84");
    }

    #[test]
    fn calculates_height_from_explicit_width_and_aspect_ratio() {
        let img = DynamicImage::new_rgba8(4, 2);

        assert_eq!(calc_size(&img, Some(6), None, Fit::Contain), Ok((6, 3)));
    }

    #[test]
    fn fits_inside_width_and_height_bounds_in_contain_mode() {
        let img = DynamicImage::new_rgba8(4, 2);

        assert_eq!(calc_size(&img, Some(6), Some(1), Fit::Contain), Ok((4, 2)));
    }

    #[test]
    fn cover_mode_sizes_to_both_bounds_and_crops_from_the_center() {
        let img = DynamicImage::ImageRgba8(ImageBuffer::from_fn(2, 4, |_, y| {
            Rgba([y as u8, 0, 0, 255])
        }));
        let resized =
            resize_image(&img, Some(2), Some(1), Fit::Cover, FilterType::Nearest).unwrap();

        assert_eq!(resized.dimensions(), (2, 2));
        assert_eq!(resized.get_pixel(0, 0), Rgba([1, 0, 0, 255]));
        assert_eq!(resized.get_pixel(0, 1), Rgba([2, 0, 0, 255]));
    }

    #[test]
    fn cover_mode_without_height_keeps_width_only_sizing() {
        let img = DynamicImage::new_rgba8(4, 2);

        assert_eq!(calc_size(&img, Some(6), None, Fit::Cover), Ok((6, 3)));
    }
}
