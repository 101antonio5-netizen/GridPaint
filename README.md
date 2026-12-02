# GridPaint

GridPaint is a small pixel art editor built with Rust and Macroquad. It provides a simple drawing canvas, a palette, color adjustment controls, canvas resizing, and PNG export.

## Features

- 16 × 16, 32 × 32, and 64 × 64 pixel canvases
- 64-color NES-inspired palette
- Hue and saturation controls
- Left-click drawing and right-click erasing
- Dedicated eraser tool
- Clear canvas action
- PNG export with transparency for empty pixels
- Resizable application window

## Requirements

- Rust and Cargo
- A graphical desktop environment
- Native graphics dependencies required by Macroquad

Install Rust using [rustup](https://rustup.rs/) if it is not already available:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

On Linux, you may need to install any system packages required by Macroquad and your graphics driver. A common setup uses the packages needed for OpenGL and windowing development.

## Building and Running

Clone the repository and enter the project directory:

```bash
git clone https://github.com/101antonio5-netizen/GridPaint.git
cd GridPaint
```

Run the editor in debug mode:

```bash
cargo run
```

For an optimized build:

```bash
cargo build --release
```

Then run the compiled executable from the project directory:

```bash
./target/release/pixel-art-editor
```

The executable name comes from the `name` field in `Cargo.toml`.

## Controls

| Action | Control |
|---|---|
| Draw | Left mouse button |
| Erase | Right mouse button |
| Select palette color | Click a palette swatch |
| Adjust hue | Click or drag the Hue control |
| Adjust saturation | Click or drag the Sat control |
| Switch canvas size | Choose 16 × 16, 32 × 32, or 64 × 64 |
| Open or close tools | Click **Tools +** or **Tools -** |
| Save PNG | Click **Save PNG (S)** or press `S` |

## Saving Images

Press `S` or use the save button in the Tools panel to export the current canvas as `pixel-art.png` in the directory where the program was launched.

The exported image is a square PNG with dimensions matching the selected canvas size. Empty pixels are stored with transparent alpha.

## Dependencies

- [Macroquad](https://github.com/not-fl3/macroquad) for the window, rendering, and input APIs
- [image](https://github.com/image-rs/image) for PNG encoding

## License

This project is licensed under the [GNU General Public License v3.0](LICENSE).
