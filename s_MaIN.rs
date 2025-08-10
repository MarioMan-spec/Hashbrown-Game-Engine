use pixels::{pixels, surfaceTexture};
use winit::{
    event::{Event,WindowEvent },
    event_loop::{ControlFlow, EventLoop},
    window::windowbuilder,
};
fn main()
{
    let event_loop = EventLoop::new();
    let window = windowbuilder::new()
    .with_title("Hashbrown 2D")
    .with_inner_size(winit::dpi::LogicalSize::new(640, 480))
     .build(&event_loop)//start copying
        .unwrap();

    let mut pixels = {
        let size = window.inner_size();
        let surface_texture = SurfaceTexture::new(size.width, size.height, &window);
        Pixels::new(size.width, size.height, surface_texture).unwrap()
    };

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Poll;

        match event {
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => *control_flow = ControlFlow::Exit,
                _ => {}
            },
            Event::RedrawRequested(_) => {
                let frame = pixels.get_frame();
                // Fill the frame with a solid color (RGBA)
                for pixel in frame.chunks_exact_mut(4) {
                    pixel[0] = 0x22; // R
                    pixel[1] = 0x33; // G
                    pixel[2] = 0x44; // B
                    pixel[3] = 0xff; // A
                }
                pixels.render().unwrap();
            }
            _ => {}
        }
        window.request_redraw();
    });


}
