use embedded_graphics::{image::Image, pixelcolor::Rgb888, prelude::*};
use embedded_graphics_simulator::sdl2::{Keycode, Mod};
use embedded_graphics_simulator::{OutputSettingsBuilder, SimulatorDisplay, SimulatorEvent, Window};
use std::time::{Duration, Instant};
use tinybmp::Bmp;

#[derive(PartialEq)]
enum Mode {
    Face,
    BadApple,
}

fn main() {
    let settings = OutputSettingsBuilder::new()
        .scale(10)
        .pixel_spacing(2)
        .build();
    let mut display = SimulatorDisplay::<Rgb888>::new(Size::new(64, 32));
    let mut window = Window::new("Proot face x3", &settings);

    let face = Bmp::<Rgb888>::from_slice(include_bytes!("../faces/face.bmp")).unwrap();    
    let video: &[u8] = include_bytes!("../animations/bad_apple.raw");
    let frames: Vec<&[u8]> = video.chunks_exact(64 * 32).collect();

    let mut mode = Mode::Face;
    let mut start = Instant::now();

    'running: loop {
        display.clear(Rgb888::BLACK).unwrap();

        match mode {
            Mode::Face => {
                Image::new(&face, Point::zero()).draw(&mut display).unwrap();
            }
            Mode::BadApple => {
                let number = (start.elapsed().as_millis() * 30 / 1000) as usize;
                if number >= frames.len() {
                    mode = Mode::Face;
                } else {
                    for (i, &b) in frames[number].iter().enumerate() {
                        let point = Point::new((i % 64) as i32, (i / 64) as i32);
                        Pixel(point, Rgb888::new(b, b, b))
                            .draw(&mut display)
                            .unwrap();
                    }
                }
            }
        }

        window.update(&display);

        for event in window.events() {
            match event {
                SimulatorEvent::Quit => break 'running,
                SimulatorEvent::KeyDown { keycode, keymod, .. }
                    if keycode == Keycode::C
                        && keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD) =>
                {
                    break 'running;
                }
                SimulatorEvent::KeyDown { keycode: Keycode::Return, repeat: false, .. } => {
                    if mode == Mode::Face {
                        mode = Mode::BadApple;
                        start = Instant::now();
                    } else {
                        mode = Mode::Face;
                    }
                }
                _ => {}
            }
        }

        std::thread::sleep(Duration::from_millis(10));
    }
}