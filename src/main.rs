use image::{Rgba, RgbaImage};
use macroquad::prelude::*;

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
    let mut eraser_selected = false;
    let mut tools_open = false;
    let mut zoom = 1.0_f32;
    let mut canvas_offset = vec2(0.0, 0.0);
    let mut pan_last_mouse = None;
    let mut status = "Left-click to draw. Right-click to erase.".to_owned();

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
                eraser_selected = false;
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
            eraser_selected = false;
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
            eraser_selected = false;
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
                screen_width() - 236.0,
                screen_height() - 260.0,
                220.0,
                202.0,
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

            let eraser_rect = Rect::new(tools_panel.x + 10.0, tools_panel.y + 10.0, 90.0, 34.0);
            draw_button(eraser_rect, "Eraser", mouse);
            if is_mouse_button_pressed(MouseButton::Left)
                && eraser_rect.contains(vec2(mouse.0, mouse.1))
            {
                eraser_selected = true;
            }

            let clear_rect = Rect::new(tools_panel.x + 110.0, tools_panel.y + 10.0, 100.0, 34.0);
            draw_button(clear_rect, "Clear", mouse);
            if is_mouse_button_pressed(MouseButton::Left)
                && clear_rect.contains(vec2(mouse.0, mouse.1))
            {
                pixels.fill(None);
                status = "Canvas cleared.".to_owned();
            }

            let zoom_out_rect = Rect::new(tools_panel.x + 10.0, tools_panel.y + 54.0, 48.0, 34.0);
            draw_button(zoom_out_rect, "-", mouse);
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
                tools_panel.x + 72.0,
                tools_panel.y + 77.0,
                16.0,
                WHITE,
            );
            let zoom_in_rect = Rect::new(tools_panel.x + 162.0, tools_panel.y + 54.0, 48.0, 34.0);
            draw_button(zoom_in_rect, "+", mouse);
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

            let save_rect = Rect::new(tools_panel.x + 10.0, tools_panel.y + 98.0, 200.0, 34.0);
            draw_button(save_rect, "Save PNG  (S)", mouse);
            if is_mouse_button_pressed(MouseButton::Left)
                && save_rect.contains(vec2(mouse.0, mouse.1))
            {
                status = match save_png(&pixels, canvas_size) {
                    Ok(()) => "Saved pixel-art.png".to_owned(),
                    Err(error) => format!("Could not save PNG: {error}"),
                };
            }

            draw_text(
                "Left-click: draw   Right-click: erase",
                tools_panel.x + 10.0,
                tools_panel.y + 156.0,
                13.0,
                Color::from_rgba(190, 195, 207, 255),
            );
            draw_text(
                "Wheel: zoom   Middle-drag: pan",
                tools_panel.x + 10.0,
                tools_panel.y + 180.0,
                13.0,
                Color::from_rgba(190, 195, 207, 255),
            );
        }

        if is_key_pressed(KeyCode::S) {
            status = match save_png(&pixels, canvas_size) {
                Ok(()) => "Saved pixel-art.png".to_owned(),
                Err(error) => format!("Could not save PNG: {error}"),
            };
        }

        let cell_size = display_size * zoom / canvas_size as f32;
        let canvas_draw_x = canvas_x + canvas_offset.x;
        let canvas_draw_y = canvas_y + canvas_offset.y;
        draw_canvas(&pixels, canvas_draw_x, canvas_draw_y, cell_size, canvas_size);

        if let Some((x, y)) =
            canvas_pixel(mouse, canvas_draw_x, canvas_draw_y, cell_size, canvas_size)
        {
            if is_mouse_button_down(MouseButton::Left) {
                pixels[y * canvas_size + x] = if eraser_selected {
                    None
                } else {
                    Some(selected_color)
                };
            } else if is_mouse_button_down(MouseButton::Right) {
                pixels[y * canvas_size + x] = None;
            }
        }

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
    let text_size = measure_text(label, None, 16, 1.0);
    draw_text(
        label,
        rect.x + (rect.w - text_size.width) / 2.0,
        rect.y + (rect.h + text_size.height) / 2.0 - 3.0,
        16.0,
        WHITE,
    );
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

fn save_png(pixels: &[Option<[u8; 4]>], canvas_size: usize) -> Result<(), image::ImageError> {
    let mut image = RgbaImage::new(canvas_size as u32, canvas_size as u32);
    for (index, pixel) in pixels.iter().enumerate() {
        let color = pixel.unwrap_or([0, 0, 0, 0]);
        image.put_pixel(
            (index % canvas_size) as u32,
            (index / canvas_size) as u32,
            Rgba(color),
        );
    }
    image.save("pixel-art.png")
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
}
