use clap::Parser;
use image::{DynamicImage, ImageReader};
use std::io::{self, Cursor, Read, Write};

extern crate image_preview;

#[derive(Parser)]
#[command(version)]
struct Cli {
    #[arg(
        help = "Input image file, or - to read from standard input (supported formats: PNG, JPEG, GIF, WebP, PNM, TIFF, TGA, DDS, BMP, ICO, HDR, OpenEXR, Farbfeld, AVIF, QOI)"
    )]
    filename: String,
    #[arg(
        long,
        help = "When supplied, forces true-colour rendering. Otherwise, true colour is selected when COLORTERM or TERM indicates support; indexed colour is used when support is not indicated. Detection is best-effort and may be inaccurate with some terminals or multiplexers."
    )]
    true_color: bool,
    #[arg(
        long,
        help = "Resize filter used when scaling for the terminal (allowed values: nearest, triangle, catmullrom, gaussian, lanczos3)",
        default_value = "lanczos3"
    )]
    filter_type: String,
    #[arg(
        long,
        short,
        help = "When supplied, limits the image width to the number of columns, else probes the terminal to determine the displayable width."
    )]
    width: Option<u32>,
    #[arg(
        long,
        help = "When supplied, limits the image height to the number of terminal rows."
    )]
    height: Option<u32>,
    #[arg(
        long,
        help = "How the image fits within the width and height limits (allowed values: contain, cover)",
        default_value = "contain"
    )]
    fit: String,
}

fn supports_true_color(colorterm: Option<&str>, term: Option<&str>) -> bool {
    colorterm.is_some_and(|value| {
        value.trim().eq_ignore_ascii_case("truecolor") || value.trim().eq_ignore_ascii_case("24bit")
    }) || term.is_some_and(|value| {
        let value = value.trim().to_ascii_lowercase();
        value.ends_with("-direct")
            || value.ends_with("-truecolor")
            || matches!(
                value.as_str(),
                "alacritty"
                    | "foot"
                    | "foot-extra"
                    | "kitty"
                    | "wezterm"
                    | "xterm-ghostty"
                    | "xterm-kitty"
            )
    })
}

fn use_true_color(force: bool, colorterm: Option<&str>, term: Option<&str>) -> bool {
    force || supports_true_color(colorterm, term)
}

fn load_image<R: Read>(filename: &str, mut stdin: R) -> Result<DynamicImage, String> {
    if filename == "-" {
        let mut data = Vec::new();
        stdin
            .read_to_end(&mut data)
            .map_err(|error| format!("Failed to read image data from standard input: {error}"))?;
        if data.is_empty() {
            return Err("No image data received on standard input".to_owned());
        }

        ImageReader::new(Cursor::new(data))
            .with_guessed_format()
            .map_err(|error| {
                format!("Unable to determine image format from standard input: {error}")
            })?
            .decode()
            .map_err(|error| format!("Cannot decode image data from standard input: {error}"))
    } else {
        ImageReader::open(filename)
            .map_err(|error| format!("Cannot open image file '{filename}': {error}"))?
            .decode()
            .map_err(|error| format!("Cannot decode image file '{filename}': {error}"))
    }
}

fn main() -> std::process::ExitCode {
    let args = Cli::parse();
    let stdin = io::stdin();
    let img = match load_image(&args.filename, stdin.lock()) {
        Ok(img) => img,
        Err(error) => {
            eprintln!("Error: {error}");
            return std::process::ExitCode::FAILURE;
        }
    };
    let filter_type =
        image_preview::parse_filter_type(&args.filter_type).expect("Unsupported filter type");
    let fit = image_preview::fit_from_str(&args.fit).expect("Unsupported fit mode");
    let resized_img =
        match image_preview::resize_image(&img, args.width, args.height, fit, filter_type) {
            Ok(img) => img,
            Err(error) => {
                eprintln!("Error: {error}; check the --width and --height parameters.");
                return std::process::ExitCode::FAILURE;
            }
        };

    let colorterm = std::env::var("COLORTERM").ok();
    let term = std::env::var("TERM").ok();
    let pixel_renderer =
        match use_true_color(args.true_color, colorterm.as_deref(), term.as_deref()) {
            true => image_preview::true_color,
            false => image_preview::indexed,
        };
    let mut buf = Vec::new();
    for y in (0..resized_img.height() - 1).step_by(2) {
        for x in 0..resized_img.width() {
            buf.write_all(pixel_renderer(&resized_img, x, y).as_bytes())
                .unwrap();
        }
        buf.write_all(b"\x1b[m\n").unwrap();
    }
    io::stdout().write_all(&buf).unwrap();
    std::process::ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::Cli;
    use clap::Parser;
    use image::{DynamicImage, GenericImageView, ImageFormat};
    use std::io::Cursor;

    fn png_data() -> Vec<u8> {
        let image = DynamicImage::new_rgba8(2, 2);
        let mut data = Cursor::new(Vec::new());
        image.write_to(&mut data, ImageFormat::Png).unwrap();
        data.into_inner()
    }

    #[test]
    fn parses_explicit_cli_options() {
        let args = Cli::try_parse_from([
            "image-preview",
            "sample.png",
            "--true-color",
            "--filter-type",
            "triangle",
            "-w",
            "80",
        ])
        .unwrap();

        assert_eq!(args.filename, "sample.png");
        assert!(args.true_color);
        assert_eq!(args.filter_type, "triangle");
        assert_eq!(args.width, Some(80));
        assert_eq!(args.height, None);
        assert_eq!(args.fit, "contain");
    }

    #[test]
    fn uses_cli_defaults() {
        let args = Cli::try_parse_from(["image-preview", "sample.png"]).unwrap();

        assert!(!args.true_color);
        assert_eq!(args.filter_type, "lanczos3");
        assert_eq!(args.width, None);
        assert_eq!(args.height, None);
        assert_eq!(args.fit, "contain");
    }

    #[test]
    fn parses_height_and_fit_options() {
        let args = Cli::try_parse_from([
            "image-preview",
            "sample.png",
            "--height",
            "24",
            "--fit",
            "cover",
        ])
        .unwrap();

        assert_eq!(args.height, Some(24));
        assert_eq!(args.fit, "cover");
    }

    #[test]
    fn accepts_standard_input_as_the_filename() {
        let args = Cli::try_parse_from(["image-preview", "-"]).unwrap();

        assert_eq!(args.filename, "-");
    }

    #[test]
    fn decodes_image_data_from_standard_input() {
        let image = super::load_image("-", Cursor::new(png_data())).unwrap();

        assert_eq!(image.dimensions(), (2, 2));
    }

    #[test]
    fn reports_empty_standard_input() {
        let error = super::load_image("-", Cursor::new(Vec::new())).unwrap_err();

        assert_eq!(error, "No image data received on standard input");
    }

    #[test]
    fn reports_invalid_image_data_from_standard_input() {
        let error = super::load_image("-", Cursor::new(b"not an image")).unwrap_err();

        assert!(error.starts_with("Cannot decode image data from standard input:"));
    }

    #[test]
    fn detects_true_color_from_environment_indicators() {
        assert!(super::supports_true_color(Some("truecolor"), None));
        assert!(super::supports_true_color(Some("24bit"), None));
        assert!(super::supports_true_color(None, Some("xterm-direct")));
        assert!(super::supports_true_color(None, Some("xterm-ghostty")));
        assert!(super::supports_true_color(None, Some("xterm-kitty")));
        assert!(super::supports_true_color(Some("TRUECOLOR"), None));
    }

    #[test]
    fn falls_back_when_true_color_support_is_not_indicated() {
        assert!(!super::supports_true_color(None, None));
        assert!(!super::supports_true_color(Some("unknown"), None));
        assert!(!super::supports_true_color(None, Some("xterm-256color")));
        assert!(!super::supports_true_color(
            Some("unknown"),
            Some("unknown")
        ));
    }

    #[test]
    fn explicit_flag_forces_true_color() {
        assert!(super::use_true_color(true, None, None));
        assert!(super::use_true_color(
            true,
            Some("unknown"),
            Some("unknown")
        ));
        assert!(!super::use_true_color(false, None, None));
        assert!(super::use_true_color(false, Some("24bit"), None));
    }
}
