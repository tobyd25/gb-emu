use std::error::Error;
use std::sync::Arc;

use pixels::{Pixels, SurfaceTexture};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

use crate::gameboy::GameBoy;

/// Native Game Boy (DMG) horizontal resolution in pixels.
pub const GB_WIDTH: u32 = 160;
/// Native Game Boy (DMG) vertical resolution in pixels.
pub const GB_HEIGHT: u32 = 144;
/// Default integer scaling factor for the initial window size.
pub const DEFAULT_SCALE: u32 = 4;

struct EmulatorWindow {
    title: String,
    width: u32,
    height: u32,
    scale: u32,
    window: Option<Arc<Window>>,
    pixels: Option<Pixels<'static>>,
    gb: GameBoy,
    has_printed_halt: bool,
}

impl EmulatorWindow {
    fn new(title: impl Into<String>, width: u32, height: u32, scale: u32, gb: GameBoy) -> Self {
        Self {
            title: title.into(),
            width,
            height,
            scale: scale.max(1),
            window: None,
            pixels: None,
            gb: gb,
            has_printed_halt: false,
        }
    }
}

impl ApplicationHandler for EmulatorWindow {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let window_size = LogicalSize::new(
            f64::from(self.width * self.scale),
            f64::from(self.height * self.scale),
        );
        let min_size = LogicalSize::new(f64::from(self.width), f64::from(self.height));

        let attrs = Window::default_attributes()
            .with_title(&self.title)
            .with_inner_size(window_size)
            .with_min_inner_size(min_size);

        let window = match event_loop.create_window(attrs) {
            Ok(w) => Arc::new(w),
            Err(err) => {
                eprintln!("Failed to create window: {err}");
                event_loop.exit();
                return;
            }
        };

        let physical_size = window.inner_size();
        let surface_texture = SurfaceTexture::new(
            physical_size.width.max(1),
            physical_size.height.max(1),
            Arc::clone(&window),
        );

        let mut pixels = match Pixels::new(self.width, self.height, surface_texture) {
            Ok(p) => p,
            Err(err) => {
                eprintln!("Failed to initialize pixels framebuffer: {err}");
                event_loop.exit();
                return;
            }
        };

        // Initialize the framebuffer to opaque black.
        for pixel in pixels.frame_mut().chunks_exact_mut(4) {
            pixel.copy_from_slice(&[0x00, 0x00, 0x00, 0xFF]);
        }

        window.request_redraw();
        self.window = Some(window);
        self.pixels = Some(pixels);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                if size.width > 0 && size.height > 0 {
                    if let Some(pixels) = &mut self.pixels {
                        if let Err(err) = pixels.resize_surface(size.width, size.height) {
                            eprintln!("Failed to resize pixels surface: {err}");
                            event_loop.exit();
                        }
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                if let Some(pixels) = &mut self.pixels {

                    // The main loop: steps until PPU wants to draw.
                    // Temporarily runs 1000 instructions between draws.
                    for _ in 0..1000 {
                        if self.gb.cpu.halted {
                            if !self.has_printed_halt {
                                println!("Halted after {} cycles.", self.gb.cpu.cycles);
                                println!("{:#?}", self.gb.cpu.regs);
                                self.has_printed_halt = true;
                            }
                            // break;
                        }
                        self.gb.step();

                    }

                    let frame = pixels.frame_mut();
                    let framebuffer = self.gb.get_framebuffer();
                    frame.copy_from_slice(framebuffer);
                    
                    if let Err(err) = pixels.render() {
                        eprintln!("Failed to render pixels frame: {err}");
                        event_loop.exit();
                    }
                }

                // Keep emulator running
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            _ => {}
        }
    }
}

/// Opens a window backed by a `pixels` framebuffer at the Game Boy's native 160x144 resolution scaled by `DEFAULT_SCALE`.
pub fn run_gameboy(gb: GameBoy) -> Result<(), Box<dyn Error>> {
    let event_loop = EventLoop::new()?;
    let mut app = EmulatorWindow::new("gb-emu", GB_WIDTH, GB_HEIGHT, DEFAULT_SCALE, gb); 
    event_loop.run_app(&mut app)?;
    Ok(())
}
