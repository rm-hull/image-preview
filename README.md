# Image Preview

This program takes in an image file, and
using ANSI escape sequences, outputs a low-fidelity preview of the image in the terminal.
Inspired in part by the **asciiblock** emulator [here](https://github.com/rm-hull/luma.emulator).

Supported image formats: PNG, JPEG, GIF, WebP, PNM, TIFF, TGA, DDS, BMP, ICO, HDR, OpenEXR, Farbfeld, AVIF, and QOI.

![screenshot](./docs/screenshot.webp)

## Install

Install the latest release with [Homebrew](https://brew.sh/):

```console
brew install rm-hull/tap/image-preview
```

## Build from source

Install the [Rust toolchain](https://www.rust-lang.org/tools/install), then clone the repository and build the release binary:

```console
git clone https://github.com/rm-hull/image-preview.git
cd image-preview
cargo build --release
```

The binary is available at `target/release/image-preview`.

```console
$ target/release/image-preview --help
Usage: image-preview [OPTIONS] <FILENAME>

Arguments:
  <FILENAME>  Input image file, or - to read from standard input (supported formats: PNG, JPEG, GIF, WebP, PNM, TIFF, TGA, DDS, BMP, ICO, HDR, OpenEXR, Farbfeld, AVIF, QOI)

Options:
      --true-color                 When supplied, forces true-colour rendering. Otherwise, true colour is selected when COLORTERM or TERM indicates support; indexed colour is used when support is not indicated. Detection is best-effort and may be inaccurate with some terminals or multiplexers.
      --filter-type <FILTER_TYPE>  Resize filter used when scaling for the terminal [default: lanczos3] [possible values: nearest, triangle, catmullrom, gaussian, lanczos3]
  -w, --width <WIDTH>              When supplied, limits the image width to the number of columns, else probes the terminal to determine the displayable width.
      --height <HEIGHT>            When supplied, limits the image height to the number of terminal rows.
      --fit <FIT>                  How the image fits within the width and height limits [default: contain] [possible values: contain, cover]
  -h, --help                       Print help
  -V, --version                    Print version

$ target/release/image-preview --version
image-preview 0.1.1
```

Pass `-` as the filename to read image data from standard input, for example `image-preview - < image.png` or `cat image.png | image-preview -`. Empty or invalid input is reported as an error.

By default, the CLI enables true-colour rendering when `COLORTERM` is set to `truecolor` or `24bit`, or when `TERM` matches a recognized true-colour terminal identifier (including `*-direct` and `*-truecolor`). If neither indicates support, it uses the nearest colour from the 255 indexed colours of the standard ANSI palette. This environment-based heuristic is best-effort: terminal and multiplexer configuration can make it inaccurate. Pass `--true-color` to force true-colour rendering.

By default, the image is sized using the available terminal width, preserving the existing width-only behavior. Use `--height` to add a maximum height in terminal rows; each row represents two image pixels because previews use the lower-half block character. `--fit contain` (the default) shows the whole image within the width and height limits, potentially leaving unused space. `--fit cover` fills both limits and center-crops the excess from the image; this may cut off content at the top/bottom or sides depending on the image and terminal aspect ratios. Without `--height`, both fit modes retain width-only sizing and no crop is needed.
