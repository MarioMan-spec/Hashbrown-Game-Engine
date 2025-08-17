use pixels::{Pixels, SurfaceTexture};
use winit::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};
use rusttype::{Font, Scale, point};

fn main() {
    // Create window
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("Splash Screen")
        .with_inner_size(winit::dpi::LogicalSize::new(800.0, 600.0))
        .build(&event_loop)
        .unwrap();

    // Create pixels framebuffer
    let size = window.inner_size();
    let mut pixels = Pixels::new(size.width, size.height, SurfaceTexture::new(size.width, size.height, &window)).unwrap();

    // Load Pacifico font
    let font_data: &[u8] = include_bytes!("Pacifico.ttf"); // Put Pacifico.ttf in your project folder
    let font = Font::try_from_bytes(font_data).unwrap();
    let scale = Scale::uniform(60.0); // Font size

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => *control_flow = ControlFlow::Exit,
                _ => {}
            },
            Event::RedrawRequested(_) => {
                let frame = pixels.get_frame();

                // Clear frame to black
                for pixel in frame.chunks_exact_mut(4) {
                    pixel[0] = 0;   // R
                    pixel[1] = 0;   // G
                    pixel[2] = 0;   // B
                    pixel[3] = 255; // A
                }

                // Draw "HashBrown" top-left
                draw_colored_text(frame, size.width as usize, size.height as usize, &font, scale, 10.0, 50.0);

                // Draw "HashBrown" left-middle
                let left_middle_y = (size.height as f32 / 2.0) - 30.0;
                draw_colored_text(frame, size.width as usize, size.height as usize, &font, scale, 10.0, left_middle_y);

                pixels.render().unwrap();
            }
            _ => {}
        }

        window.request_redraw();
    });
}

// Draw "Hash" in purple and "Brown" in yellow
fn draw_colored_text(frame: &mut [u8], width: usize, _height: usize, font: &Font, scale: Scale, x_pos: f32, y_pos: f32) {
    draw_text_part(frame, width, font, scale, x_pos, y_pos, "Hash", [128, 0, 128]);      // Purple
    draw_text_part(frame, width, font, scale, x_pos + 180.0, y_pos, "Brown", [255, 255, 0]); // Yellow
}

// Draw a single text part at a position with color
fn draw_text_part(frame: &mut [u8], width: usize, font: &Font, scale: Scale, x_pos: f32, y_pos: f32, text: &str, color: [u8; 3]) {
    let v_metrics = font.v_metrics(scale);
    let offset = point(x_pos, y_pos + v_metrics.ascent);

    for glyph in font.layout(text, scale, offset) {
        if let Some(bb) = glyph.pixel_bounding_box() {
            glyph.draw(|x, y, v| {
                let x = x as i32 + bb.min.x;
                let y = y as i32 + bb.min.y;
                if x >= 0 && (x as usize) < width {
                    let i = ((y as usize) * width + x as usize) * 4;
                    if i + 3 < frame.len() {
                        frame[i] = color[0];      // R
                        frame[i + 1] = color[1];  // G
                        frame[i + 2] = color[2];  // B
                        frame[i + 3] = (v * 255.0) as u8; // Alpha
                    }
                }
            });
        }
    }
}
