use image::{Rgba, RgbaImage};
use macroquad::prelude::*;
use std::path::{Path, PathBuf};

const PALETTE: [[u8; 4]; 64] = [
    [124, 124, 124, 255], [0, 0, 252, 255], [0, 0, 188, 255], [68, 40, 188, 255],
    [148, 0, 132, 255], [168, 0, 32, 255], [168, 16, 0, 255], [136, 20, 0, 255],
    [80, 48, 0, 255], [0, 120, 0, 255], [0, 104, 0, 255], [0, 88, 0, 255],
    [0, 64, 88, 255], [0, 0, 0, 255], [0, 0, 0, 255], [0, 0, 0, 255],
    [188, 188, 188, 255], [0, 120, 248, 255], [0, 88, 248, 255], [104, 68, 252, 255],
    [216, 0, 204, 255], [228, 0, 88, 255], [248, 56, 0, 255], [228, 92, 16, 255],
    [172, 124, 0, 255], [0, 184, 0, 255], [0, 168, 0, 255], [0, 168, 68, 255],
    [0, 136, 136, 255], [0, 0, 0, 255], [0, 0, 0, 255], [0, 0, 0, 255],
    [248, 248, 248, 255], [60, 188, 252, 255], [104, 136, 252, 255], [152, 120, 248, 255],
    [248, 120, 248, 255], [248, 88, 152, 255], [248, 120, 88, 255], [252, 160, 68, 255],
    [248, 184, 0, 255], [184, 248, 24, 255], [88, 216, 84, 255], [88, 248, 152, 255],
    [0, 232, 216, 255], [120, 120, 120, 255], [0, 0, 0, 255], [0, 0, 0, 255],
    [252, 252, 252, 255], [164, 228, 252, 255], [184, 184, 248, 255], [216, 184, 248, 255],
    [248, 184, 248, 255], [248, 164, 192, 255], [240, 208, 176, 255], [252, 224, 168, 255],
    [248, 216, 120, 255], [216, 248, 120, 255], [184, 248, 184, 255], [184, 248, 216, 255],
    [0, 252, 252, 255], [248, 216, 248, 255], [0, 0, 0, 255], [0, 0, 0, 255],
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tool {
    Brush,
    Bucket,
    Spray,
    Square,
    Circle,
    Eraser,
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Pixel Art Editor".to_owned(),
        window_width: 1000,
        window_height: 720,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut canvas_size = 32;
    let mut pixels = vec![None; canvas_size * canvas_size];
    let mut selected_color = PALETTE[0];
    let mut base_color = PALETTE[0];
    let mut selected_palette = Some(0);
    let (mut hue, mut saturation, mut value) = rgb_to_hsv(base_color);
    let mut selected_tool = Tool::Brush;
    let mut shape_tool = None;
    let mut shape_start = None;
    let mut shape_end = None;
    let mut tools_open = false;
    let mut zoom = 1.0_f32;
    let mut canvas_offset = vec2(0.0, 0.0);
    let mut pan_last_mouse = None;
    let mut status = "Left-click to draw. Right-click to erase.".to_owned();
    let brush_icon = Texture2D::from_file_with_format(include_bytes!("../brush.png"), Some(ImageFormat::Png));
    let bucket_icon = Texture2D::from_file_with_format(include_bytes!("../bucket.png"), Some(ImageFormat::Png));
    let spray_icon = Texture2D::from_file_with_format(include_bytes!("../spray.png"), Some(ImageFormat::Png));
    brush_icon.set_filter(FilterMode::Nearest);
    bucket_icon.set_filter(FilterMode::Nearest);
    spray_icon.set_filter(FilterMode::Nearest);

    loop {
        clear_background(Color::from_rgba(27, 29, 38, 255));

        let canvas_x = 28.0;
        let canvas_y = 84.0;
        let panel_width = 330.0;
        let display_size = (screen_width() - canvas_x - panel_width - 60.0)
            .min(screen_height() - 138.0)
            .max(1.0);
        let canvas_view = Rect::new(canvas_x, canvas_y, display_size, display_size);
        let panel_x = canvas_x + display_size + 32.0;

        draw_text("PIXEL ART EDITOR", 28.0, 40.0, 26.0, WHITE);
        draw_text(
            &format!("{canvas_size} x {canvas_size}"),
            canvas_x,
            canvas_y - 14.0,
            16.0,
            Color::from_rgba(170, 177, 194, 255),
        );

        let mouse = mouse_position();
        let mouse_position = vec2(mouse.0, mouse.1);
        if canvas_view.contains(mouse_position) {
            let wheel_delta = mouse_wheel().1;
            if wheel_delta != 0.0 {
                let next_zoom = (zoom * 1.1_f32.powf(wheel_delta)).clamp(1.0, 8.0);
                canvas_offset = zoom_offset_at(
                    canvas_offset,
                    zoom,
                    next_zoom,
                    mouse_position - vec2(canvas_x, canvas_y),
                );
                zoom = next_zoom;
                canvas_offset = clamp_canvas_offset(canvas_offset, display_size, zoom);
            }
        }

        if is_mouse_button_pressed(MouseButton::Middle) && canvas_view.contains(mouse_position) {
            pan_last_mouse = Some(mouse_position);
        }
        if is_mouse_button_down(MouseButton::Middle) {
            if let Some(last_mouse) = pan_last_mouse {
                canvas_offset += mouse_position - last_mouse;
                canvas_offset = clamp_canvas_offset(canvas_offset, display_size, zoom);
                pan_last_mouse = Some(mouse_position);
            }
        } else {
            pan_last_mouse = None;
        }

        let palette_y = canvas_y + 26.0;
        draw_text("NES Palette", panel_x, palette_y - 10.0, 20.0, WHITE);
        let in_palette = draw_palette(panel_x, palette_y, mouse, selected_palette);
        if let Some(index) = in_palette {
            if is_mouse_button_pressed(MouseButton::Left) {
                selected_palette = Some(index);
                base_color = PALETTE[index];
                selected_color = base_color;
                (hue, saturation, value) = rgb_to_hsv(base_color);
                if selected_tool == Tool::Eraser {
                    selected_tool = Tool::Brush;
                }
            }
        }

        let hue_rect = draw_hue_picker(panel_x + 286.0, palette_y, 20.0, 275.0, hue, mouse);
        if is_mouse_button_down(MouseButton::Left)
            && hue_rect.contains(vec2(mouse.0, mouse.1))
        {
            hue = ((mouse.1 - hue_rect.y) / hue_rect.h).clamp(0.0, 1.0) * 360.0;
            let mut adjusted = hsv_to_rgb(hue, saturation, value);
            adjusted[3] = base_color[3];
            selected_color = adjusted;
            if selected_tool == Tool::Eraser {
                selected_tool = Tool::Brush;
            }
        }

        let saturation_rect = draw_saturation_picker(
            panel_x + 310.0,
            palette_y,
            20.0,
            275.0,
            hue,
            saturation,
            value,
            mouse,
        );
        if is_mouse_button_down(MouseButton::Left)
            && saturation_rect.contains(vec2(mouse.0, mouse.1))
        {
            saturation = ((mouse.1 - saturation_rect.y) / saturation_rect.h).clamp(0.0, 1.0);
            let mut adjusted = hsv_to_rgb(hue, saturation, value);
            adjusted[3] = base_color[3];
            selected_color = adjusted;
            if selected_tool == Tool::Eraser {
                selected_tool = Tool::Brush;
            }
        }

        let size_label_y = palette_y + 311.0;
        draw_text("Canvas size", panel_x, size_label_y, 18.0, WHITE);
        for (index, size) in [16, 32, 64].into_iter().enumerate() {
            let rect = Rect::new(panel_x + index as f32 * 88.0, size_label_y + 10.0, 78.0, 34.0);
            draw_button(rect, &format!("{size} x {size}"), mouse);
            if is_mouse_button_pressed(MouseButton::Left)
                && rect.contains(vec2(mouse.0, mouse.1))
                && size != canvas_size
            {
                pixels = resize_canvas(&pixels, canvas_size, size);
                canvas_size = size;
                status = format!("Canvas resized to {size} x {size}.");
            }
        }

        let tools_toggle = Rect::new(screen_width() - 112.0, screen_height() - 52.0, 92.0, 34.0);
        draw_button(tools_toggle, if tools_open { "Tools -" } else { "Tools +" }, mouse);
        if is_mouse_button_pressed(MouseButton::Left)
            && tools_toggle.contains(vec2(mouse.0, mouse.1))
        {
            tools_open = !tools_open;
        }

        if tools_open {
            let tools_panel = Rect::new(
                screen_width() - 260.0,
                screen_height() - 358.0,
                244.0,
                300.0,
            );
            draw_rectangle(
                tools_panel.x,
                tools_panel.y,
                tools_panel.w,
                tools_panel.h,
                Color::from_rgba(38, 41, 53, 255),
            );
            draw_rectangle_lines(
                tools_panel.x,
                tools_panel.y,
                tools_panel.w,
                tools_panel.h,
                1.0,
                Color::from_rgba(103, 110, 130, 255),
            );

            let brush_rect = Rect::new(tools_panel.x + 10.0, tools_panel.y + 10.0, 70.0, 34.0);
            draw_tool_button(brush_rect, "Brush", Some(&brush_icon), selected_tool == Tool::Brush, mouse);
            if is_mouse_button_pressed(MouseButton::Left) && brush_rect.contains(mouse_position) {
                selected_tool = Tool::Brush;
            }
            let bucket_rect = Rect::new(tools_panel.x + 87.0, tools_panel.y + 10.0, 70.0, 34.0);
            draw_tool_button(bucket_rect, "Bucket", Some(&bucket_icon), selected_tool == Tool::Bucket, mouse);
            if is_mouse_button_pressed(MouseButton::Left) && bucket_rect.contains(mouse_position) {
                selected_tool = Tool::Bucket;
            }
            let spray_rect = Rect::new(tools_panel.x + 164.0, tools_panel.y + 10.0, 70.0, 34.0);
            draw_tool_button(spray_rect, "Spray", Some(&spray_icon), selected_tool == Tool::Spray, mouse);
            if is_mouse_button_pressed(MouseButton::Left) && spray_rect.contains(mouse_position) {
                selected_tool = Tool::Spray;
            }

            let square_rect = Rect::new(tools_panel.x + 10.0, tools_panel.y + 52.0, 108.0, 34.0);
            draw_tool_button(square_rect, "Square", None, selected_tool == Tool::Square, mouse);
            if is_mouse_button_pressed(MouseButton::Left) && square_rect.contains(mouse_position) {
                selected_tool = Tool::Square;
            }
            let circle_rect = Rect::new(tools_panel.x + 126.0, tools_panel.y + 52.0, 108.0, 34.0);
            draw_tool_button(circle_rect, "Circle", None, selected_tool == Tool::Circle, mouse);
            if is_mouse_button_pressed(MouseButton::Left) && circle_rect.contains(mouse_position) {
                selected_tool = Tool::Circle;
            }

            let eraser_rect = Rect::new(tools_panel.x + 10.0, tools_panel.y + 94.0, 108.0, 34.0);
            draw_tool_button(eraser_rect, "Eraser", None, selected_tool == Tool::Eraser, mouse);
            if is_mouse_button_pressed(MouseButton::Left) && eraser_rect.contains(mouse_position) {
                selected_tool = Tool::Eraser;
            }
            let clear_rect = Rect::new(tools_panel.x + 126.0, tools_panel.y + 94.0, 108.0, 34.0);
            draw_menu_button(clear_rect, "Clear", mouse);
            if is_mouse_button_pressed(MouseButton::Left)
                && clear_rect.contains(vec2(mouse.0, mouse.1))
            {
                pixels.fill(None);
                status = "Canvas cleared.".to_owned();
            }

            let zoom_out_rect = Rect::new(tools_panel.x + 10.0, tools_panel.y + 136.0, 48.0, 34.0);
            draw_menu_button(zoom_out_rect, "-", mouse);
            if is_mouse_button_pressed(MouseButton::Left)
                && zoom_out_rect.contains(vec2(mouse.0, mouse.1))
            {
                let next_zoom = (zoom / 1.25).max(1.0);
                canvas_offset = zoom_offset_at(
                    canvas_offset,
                    zoom,
                    next_zoom,
                    vec2(display_size / 2.0, display_size / 2.0),
                );
                zoom = next_zoom;
                canvas_offset = clamp_canvas_offset(canvas_offset, display_size, zoom);
            }
            draw_text(
                &format!("{:.0}%", zoom * 100.0),
                tools_panel.x + 91.0,
                tools_panel.y + 159.0,
                14.0,
                WHITE,
            );
            let zoom_in_rect = Rect::new(tools_panel.x + 186.0, tools_panel.y + 136.0, 48.0, 34.0);
            draw_menu_button(zoom_in_rect, "+", mouse);
            if is_mouse_button_pressed(MouseButton::Left)
                && zoom_in_rect.contains(vec2(mouse.0, mouse.1))
            {
                let next_zoom = (zoom * 1.25).min(8.0);
                canvas_offset = zoom_offset_at(
                    canvas_offset,
                    zoom,
                    next_zoom,
                    vec2(display_size / 2.0, display_size / 2.0),
                );
                zoom = next_zoom;
                canvas_offset = clamp_canvas_offset(canvas_offset, display_size, zoom);
            }

            let save_rect = Rect::new(tools_panel.x + 10.0, tools_panel.y + 178.0, 224.0, 34.0);
            draw_menu_button(save_rect, "Save As PNG  (S)", mouse);
            if is_mouse_button_pressed(MouseButton::Left)
                && save_rect.contains(vec2(mouse.0, mouse.1))
            {
                status = match save_as_png(&pixels, canvas_size) {
                    Ok(Some(path)) => format!("Saved {}", path.display()),
                    Ok(None) => "Save cancelled.".to_owned(),
                    Err(error) => format!("Could not save PNG: {error}"),
                };
            }

            draw_text(
                "Left-click: draw   Right-click: erase",
                tools_panel.x + 10.0,
                tools_panel.y + 238.0,
                12.0,
                Color::from_rgba(190, 195, 207, 255),
            );
            draw_text(
                "Drag square/circle to draw a shape",
                tools_panel.x + 10.0,
                tools_panel.y + 260.0,
                12.0,
                Color::from_rgba(190, 195, 207, 255),
            );
        }

        if is_key_pressed(KeyCode::S) {
            status = match save_as_png(&pixels, canvas_size) {
                Ok(Some(path)) => format!("Saved {}", path.display()),
                Ok(None) => "Save cancelled.".to_owned(),
                Err(error) => format!("Could not save PNG: {error}"),
            };
        }

        let cell_size = display_size * zoom / canvas_size as f32;
        let canvas_draw_x = canvas_x + canvas_offset.x;
        let canvas_draw_y = canvas_y + canvas_offset.y;
        let current_pixel = canvas_pixel(mouse, canvas_draw_x, canvas_draw_y, cell_size, canvas_size);
        if is_mouse_button_pressed(MouseButton::Left) {
            if let Some(point) = current_pixel {
                if matches!(selected_tool, Tool::Square | Tool::Circle) {
                    shape_start = Some(point);
                    shape_end = Some(point);
                    shape_tool = Some(selected_tool);
                } else if selected_tool == Tool::Bucket {
                    fill_bucket(&mut pixels, canvas_size, point, Some(selected_color));
                }
            }
        }

        if is_mouse_button_down(MouseButton::Left) {
            if matches!(selected_tool, Tool::Square | Tool::Circle) {
                if let Some(point) = current_pixel {
                    shape_end = Some(point);
                }
            } else if let Some((x, y)) = current_pixel {
                match selected_tool {
                    Tool::Brush => pixels[y * canvas_size + x] = Some(selected_color),
                    Tool::Spray => apply_spray(&mut pixels, canvas_size, x, y, selected_color),
                    Tool::Eraser => pixels[y * canvas_size + x] = None,
                    Tool::Bucket | Tool::Square | Tool::Circle => {}
                }
            }
        }

        if is_mouse_button_down(MouseButton::Right) {
            if let Some((x, y)) = current_pixel {
                pixels[y * canvas_size + x] = None;
            }
        }

        let mut display_pixels = pixels.clone();
        if let (Some(start), Some(end), Some(shape)) = (shape_start, shape_end, shape_tool) {
            if is_mouse_button_down(MouseButton::Left) {
                let mut preview_color = selected_color;
                preview_color[3] = 160;
                apply_shape(
                    &mut display_pixels,
                    canvas_size,
                    start,
                    end,
                    shape,
                    Some(preview_color),
                );
            }
            if is_mouse_button_released(MouseButton::Left) {
                apply_shape(
                    &mut pixels,
                    canvas_size,
                    start,
                    end,
                    shape,
                    Some(selected_color),
                );
                shape_start = None;
                shape_end = None;
                shape_tool = None;
                display_pixels.clone_from(&pixels);
            }
        }

        draw_canvas(&display_pixels, canvas_draw_x, canvas_draw_y, cell_size, canvas_size);

        draw_text(
            &status,
            28.0,
            screen_height() - 24.0,
            16.0,
            Color::from_rgba(190, 195, 207, 255),
        );

        next_frame().await;
    }
}

fn draw_canvas(
    pixels: &[Option<[u8; 4]>],
    x: f32,
    y: f32,
    cell_size: f32,
    canvas_size: usize,
) {
    for row in 0..canvas_size {
        for column in 0..canvas_size {
            let left = x + column as f32 * cell_size;
            let top = y + row as f32 * cell_size;
            let checker = if (row + column) % 2 == 0 { 53 } else { 63 };
            draw_rectangle(
                left,
                top,
                cell_size,
                cell_size,
                Color::from_rgba(checker, checker + 2, checker + 12, 255),
            );

            if let Some(color) = pixels[row * canvas_size + column] {
                draw_rectangle(
                    left,
                    top,
                    cell_size,
                    cell_size,
                    Color::from_rgba(color[0], color[1], color[2], color[3]),
                );
            }

            draw_rectangle_lines(
                left,
                top,
                cell_size,
                cell_size,
                0.5,
                Color::from_rgba(28, 30, 39, 130),
            );
        }
    }
}

fn draw_palette(x: f32, y: f32, mouse: (f32, f32), selected_color: Option<usize>) -> Option<usize> {
    let swatch_size = 30.0;
    let gap = 5.0;
    for (index, color) in PALETTE.iter().enumerate() {
        let column = index % 8;
        let row = index / 8;
        let left = x + column as f32 * (swatch_size + gap);
        let top = y + row as f32 * (swatch_size + gap);
        draw_rectangle(
            left,
            top,
            swatch_size,
            swatch_size,
            Color::from_rgba(color[0], color[1], color[2], color[3]),
        );
        let selected = selected_color == Some(index);
        draw_rectangle_lines(
            left - 2.0,
            top - 2.0,
            swatch_size + 4.0,
            swatch_size + 4.0,
            if selected { 3.0 } else { 1.0 },
            if selected {
                WHITE
            } else {
                Color::from_rgba(95, 101, 119, 255)
            },
        );

        if Rect::new(left, top, swatch_size, swatch_size).contains(vec2(mouse.0, mouse.1)) {
            return Some(index);
        }
    }
    None
}

fn draw_hue_picker(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    hue: f32,
    mouse: (f32, f32),
) -> Rect {
    draw_text("Hue", x - 1.0, y - 10.0, 18.0, WHITE);

    let rect = Rect::new(x, y, width, height);
    let segment_height = height / 60.0;
    for segment in 0..60 {
        let color = hsv_to_rgb(segment as f32 * 6.0, 1.0, 1.0);
        draw_rectangle(
            x,
            y + segment as f32 * segment_height,
            width,
            segment_height + 1.0,
            Color::from_rgba(color[0], color[1], color[2], 255),
        );
    }

    draw_rectangle_lines(x, y, width, height, 1.0, WHITE);
    let marker_y = y + hue.clamp(0.0, 360.0) / 360.0 * height;
    draw_line(
        x - 2.0,
        marker_y,
        x + width + 2.0,
        marker_y,
        2.0,
        WHITE,
    );

    if rect.contains(vec2(mouse.0, mouse.1)) {
        draw_rectangle_lines(
            x - 1.0,
            y - 1.0,
            width + 2.0,
            height + 2.0,
            1.0,
            Color::from_rgba(210, 216, 230, 255),
        );
    }
    rect
}

fn draw_saturation_picker(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    hue: f32,
    saturation: f32,
    value: f32,
    mouse: (f32, f32),
) -> Rect {
    draw_text("Sat", x - 1.0, y - 10.0, 18.0, WHITE);

    let rect = Rect::new(x, y, width, height);
    let segment_height = height / 60.0;
    for segment in 0..60 {
        let segment_saturation = segment as f32 / 59.0;
        let color = hsv_to_rgb(hue, segment_saturation, value);
        draw_rectangle(
            x,
            y + segment as f32 * segment_height,
            width,
            segment_height + 1.0,
            Color::from_rgba(color[0], color[1], color[2], 255),
        );
    }

    draw_rectangle_lines(x, y, width, height, 1.0, WHITE);
    let marker_y = y + saturation.clamp(0.0, 1.0) * height;
    draw_line(
        x - 2.0,
        marker_y,
        x + width + 2.0,
        marker_y,
        2.0,
        WHITE,
    );

    if rect.contains(vec2(mouse.0, mouse.1)) {
        draw_rectangle_lines(
            x - 1.0,
            y - 1.0,
            width + 2.0,
            height + 2.0,
            1.0,
            Color::from_rgba(210, 216, 230, 255),
        );
    }
    rect
}

fn rgb_to_hsv(color: [u8; 4]) -> (f32, f32, f32) {
    let red = color[0] as f32 / 255.0;
    let green = color[1] as f32 / 255.0;
    let blue = color[2] as f32 / 255.0;
    let max = red.max(green).max(blue);
    let min = red.min(green).min(blue);
    let delta = max - min;

    let hue = if delta == 0.0 {
        0.0
    } else if max == red {
        60.0 * (((green - blue) / delta).rem_euclid(6.0))
    } else if max == green {
        60.0 * ((blue - red) / delta + 2.0)
    } else {
        60.0 * ((red - green) / delta + 4.0)
    };
    let saturation = if max == 0.0 { 0.0 } else { delta / max };
    (hue, saturation, max)
}

fn hsv_to_rgb(hue: f32, saturation: f32, value: f32) -> [u8; 4] {
    let hue = hue.rem_euclid(360.0);
    let chroma = value * saturation;
    let secondary = chroma * (1.0 - ((hue / 60.0).rem_euclid(2.0) - 1.0).abs());
    let (red, green, blue) = match hue {
        hue if hue < 60.0 => (chroma, secondary, 0.0),
        hue if hue < 120.0 => (secondary, chroma, 0.0),
        hue if hue < 180.0 => (0.0, chroma, secondary),
        hue if hue < 240.0 => (0.0, secondary, chroma),
        hue if hue < 300.0 => (secondary, 0.0, chroma),
        _ => (chroma, 0.0, secondary),
    };
    let offset = value - chroma;
    [
        ((red + offset) * 255.0).round() as u8,
        ((green + offset) * 255.0).round() as u8,
        ((blue + offset) * 255.0).round() as u8,
        255,
    ]
}

fn draw_button(rect: Rect, label: &str, mouse: (f32, f32)) {
    draw_button_with_size(rect, label, mouse, 16);
}

fn draw_menu_button(rect: Rect, label: &str, mouse: (f32, f32)) {
    draw_button_with_size(rect, label, mouse, 14);
}

fn draw_button_with_size(rect: Rect, label: &str, mouse: (f32, f32), font_size: u16) {
    let hovered = rect.contains(vec2(mouse.0, mouse.1));
    draw_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        if hovered {
            Color::from_rgba(74, 81, 102, 255)
        } else {
            Color::from_rgba(53, 58, 74, 255)
        },
    );
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        1.0,
        Color::from_rgba(103, 110, 130, 255),
    );
    let text_size = measure_text(label, None, font_size, 1.0);
    draw_text(
        label,
        rect.x + (rect.w - text_size.width) / 2.0,
        rect.y + (rect.h + text_size.height) / 2.0 - 3.0,
        font_size as f32,
        WHITE,
    );
}

fn draw_tool_button(
    rect: Rect,
    label: &str,
    icon: Option<&Texture2D>,
    selected: bool,
    mouse: (f32, f32),
) {
    let hovered = rect.contains(vec2(mouse.0, mouse.1));
    draw_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        if selected {
            Color::from_rgba(74, 81, 102, 255)
        } else if hovered {
            Color::from_rgba(64, 70, 88, 255)
        } else {
            Color::from_rgba(53, 58, 74, 255)
        },
    );
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        if selected { 2.0 } else { 1.0 },
        if selected {
            Color::from_rgba(190, 204, 255, 255)
        } else {
            Color::from_rgba(103, 110, 130, 255)
        },
    );

    if let Some(icon) = icon {
        draw_texture_ex(
            icon,
            rect.x + 6.0,
            rect.y + 7.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(20.0, 20.0)),
                ..Default::default()
            },
        );
        draw_text(label, rect.x + 30.0, rect.y + 22.0, 12.0, WHITE);
    } else {
        let text_size = measure_text(label, None, 14, 1.0);
        draw_text(
            label,
            rect.x + (rect.w - text_size.width) / 2.0,
            rect.y + (rect.h + text_size.height) / 2.0 - 3.0,
            14.0,
            WHITE,
        );
    }
}

fn fill_bucket(
    pixels: &mut [Option<[u8; 4]>],
    canvas_size: usize,
    start: (usize, usize),
    color: Option<[u8; 4]>,
) {
    let (start_x, start_y) = start;
    if start_x >= canvas_size || start_y >= canvas_size {
        return;
    }

    let start_index = start_y * canvas_size + start_x;
    let target = pixels[start_index];
    if target == color {
        return;
    }

    let mut pending = vec![start];
    while let Some((x, y)) = pending.pop() {
        let index = y * canvas_size + x;
        if pixels[index] != target {
            continue;
        }
        pixels[index] = color;

        if x > 0 {
            pending.push((x - 1, y));
        }
        if x + 1 < canvas_size {
            pending.push((x + 1, y));
        }
        if y > 0 {
            pending.push((x, y - 1));
        }
        if y + 1 < canvas_size {
            pending.push((x, y + 1));
        }
    }
}

fn apply_spray(
    pixels: &mut [Option<[u8; 4]>],
    canvas_size: usize,
    x: usize,
    y: usize,
    color: [u8; 4],
) {
    let spray_x = x + macroquad::rand::gen_range(0, 2);
    let spray_y = y + macroquad::rand::gen_range(0, 2);
    if spray_x < canvas_size && spray_y < canvas_size {
        pixels[spray_y * canvas_size + spray_x] = Some(color);
    }
}

fn apply_shape(
    pixels: &mut [Option<[u8; 4]>],
    canvas_size: usize,
    start: (usize, usize),
    end: (usize, usize),
    shape: Tool,
    color: Option<[u8; 4]>,
) {
    if !matches!(shape, Tool::Square | Tool::Circle) {
        return;
    }

    let min_x = start.0.min(end.0);
    let max_x = start.0.max(end.0).min(canvas_size.saturating_sub(1));
    let min_y = start.1.min(end.1);
    let max_y = start.1.max(end.1).min(canvas_size.saturating_sub(1));
    if min_x >= canvas_size || min_y >= canvas_size {
        return;
    }

    let center_x = (min_x as f32 + max_x as f32) / 2.0;
    let center_y = (min_y as f32 + max_y as f32) / 2.0;
    let radius_x = ((max_x - min_x) as f32 / 2.0).max(1.0);
    let radius_y = ((max_y - min_y) as f32 / 2.0).max(1.0);
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let in_shape = shape == Tool::Square
                || ((x as f32 - center_x) / radius_x).powi(2)
                    + ((y as f32 - center_y) / radius_y).powi(2)
                    <= 1.0;
            if in_shape {
                pixels[y * canvas_size + x] = color;
            }
        }
    }
}

fn canvas_pixel(
    mouse: (f32, f32),
    canvas_x: f32,
    canvas_y: f32,
    cell_size: f32,
    canvas_size: usize,
) -> Option<(usize, usize)> {
    let (mouse_x, mouse_y) = mouse;
    let x = mouse_x - canvas_x;
    let y = mouse_y - canvas_y;
    if x < 0.0 || y < 0.0 {
        return None;
    }

    let column = (x / cell_size) as usize;
    let row = (y / cell_size) as usize;
    (column < canvas_size && row < canvas_size).then_some((column, row))
}

fn zoom_offset_at(offset: Vec2, old_zoom: f32, new_zoom: f32, anchor: Vec2) -> Vec2 {
    let canvas_point = (anchor - offset) / old_zoom;
    anchor - canvas_point * new_zoom
}

fn clamp_canvas_offset(offset: Vec2, view_size: f32, zoom: f32) -> Vec2 {
    let min_offset = view_size * (1.0 - zoom);
    vec2(
        offset.x.clamp(min_offset, 0.0),
        offset.y.clamp(min_offset, 0.0),
    )
}

fn save_png(
    pixels: &[Option<[u8; 4]>],
    canvas_size: usize,
    path: &Path,
) -> Result<(), image::ImageError> {
    let mut image = RgbaImage::new(canvas_size as u32, canvas_size as u32);
    for (index, pixel) in pixels.iter().enumerate() {
        let color = pixel.unwrap_or([0, 0, 0, 0]);
        image.put_pixel(
            (index % canvas_size) as u32,
            (index / canvas_size) as u32,
            Rgba(color),
        );
    }
    image.save(path)
}

fn save_as_png(
    pixels: &[Option<[u8; 4]>],
    canvas_size: usize,
) -> Result<Option<PathBuf>, image::ImageError> {
    let Some(path) = tinyfiledialogs::save_file_dialog("Save pixel art as PNG", "pixel-art.png")
    else {
        return Ok(None);
    };
    let path = ensure_png_extension(PathBuf::from(path));
    save_png(pixels, canvas_size, &path)?;
    Ok(Some(path))
}

fn ensure_png_extension(mut path: PathBuf) -> PathBuf {
    let has_png_extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("png"));
    if !has_png_extension {
        path.set_extension("png");
    }
    path
}

fn resize_canvas(
    pixels: &[Option<[u8; 4]>],
    old_size: usize,
    new_size: usize,
) -> Vec<Option<[u8; 4]>> {
    let mut resized = vec![None; new_size * new_size];
    let copy_size = old_size.min(new_size);
    for y in 0..copy_size {
        for x in 0..copy_size {
            resized[y * new_size + x] = pixels[y * old_size + x];
        }
    }
    resized
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_keeps_the_canvas_point_under_the_anchor() {
        let offset = vec2(-40.0, -20.0);
        let anchor = vec2(150.0, 90.0);
        let zoomed_offset = zoom_offset_at(offset, 2.0, 3.0, anchor);

        assert_eq!((anchor - offset) / 2.0, (anchor - zoomed_offset) / 3.0);
    }

    #[test]
    fn canvas_offset_stays_inside_the_view() {
        assert_eq!(
            clamp_canvas_offset(vec2(20.0, -500.0), 100.0, 3.0),
            vec2(0.0, -200.0)
        );
        assert_eq!(clamp_canvas_offset(vec2(-20.0, 15.0), 100.0, 1.0), vec2(0.0, 0.0));
    }

    #[test]
    fn bucket_fills_only_the_connected_region() {
        let boundary = Some([255, 0, 0, 255]);
        let fill = Some([0, 0, 255, 255]);
        let mut pixels = vec![
            None,
            None,
            boundary,
            None,
            boundary,
            None,
            boundary,
            None,
            None,
        ];

        fill_bucket(&mut pixels, 3, (0, 0), fill);

        assert_eq!(
            pixels,
            vec![fill, fill, boundary, fill, boundary, None, boundary, None, None]
        );
    }

    #[test]
    fn square_and_circle_shapes_fill_expected_pixels() {
        let color = Some([1, 2, 3, 255]);
        let mut square = vec![None; 25];
        apply_shape(&mut square, 5, (1, 1), (3, 3), Tool::Square, color);
        assert_eq!(square.iter().filter(|pixel| **pixel == color).count(), 9);

        let mut circle = vec![None; 25];
        apply_shape(&mut circle, 5, (1, 1), (3, 3), Tool::Circle, color);
        assert_eq!(circle.iter().filter(|pixel| **pixel == color).count(), 5);
    }

    #[test]
    fn png_extension_is_added_or_normalized() {
        assert_eq!(
            ensure_png_extension(PathBuf::from("/tmp/artwork")),
            PathBuf::from("/tmp/artwork.png")
        );
        assert_eq!(
            ensure_png_extension(PathBuf::from("/tmp/artwork.PNG")),
            PathBuf::from("/tmp/artwork.PNG")
        );
        assert_eq!(
            ensure_png_extension(PathBuf::from("/tmp/artwork.jpg")),
            PathBuf::from("/tmp/artwork.png")
        );
    }

    #[test]
    fn png_is_written_to_the_requested_path() {
        let path =
            std::env::temp_dir().join(format!("pixel-art-editor-test-{}.png", std::process::id()));
        let pixels = [Some([12, 34, 56, 255]), None];

        save_png(&pixels, 2, &path).unwrap();
        let exported = image::open(&path).unwrap().to_rgba8();

        assert_eq!(exported.get_pixel(0, 0).0, [12, 34, 56, 255]);
        assert_eq!(exported.get_pixel(1, 0).0, [0, 0, 0, 0]);
        std::fs::remove_file(path).unwrap();
    }
}
