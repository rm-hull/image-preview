use clap::Parser;
use image::ImageReader;
use std::io::{self, Write};

extern crate image_preview;

#[derive(Parser)]
#[command(version)]
struct Cli {
    filename: String,
    #[arg(
        long,
        help = "When supplied, renders the image in true colour (not supported on all terminals). The default is to use the nearest colour from the 255 indexed colours of the standard ANSI palette."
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
}

fn main() -> std::process::ExitCode {
    let args = Cli::parse();
    let img = ImageReader::open(args.filename)
        .expect("File does not exist")
        .decode()
        .expect("Cannot decode image");
    let filter_type = image_preview::from_str(&args.filter_type).expect("Unsupported filter type");
    let (width, height) = match image_preview::calc_size(&img, args.width) {
        Ok(size) => size,
        Err(error) => {
            eprintln!("Error: {error}; use the --width parameter to specify the image width.");
            return std::process::ExitCode::FAILURE;
        }
    };
    let resized_img = img.resize(width, height, filter_type);

    let pixel_renderer = match args.true_color {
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
    }

    #[test]
    fn uses_cli_defaults() {
        let args = Cli::try_parse_from(["image-preview", "sample.png"]).unwrap();

        assert!(!args.true_color);
        assert_eq!(args.filter_type, "lanczos3");
        assert_eq!(args.width, None);
    }
}
