mod chip8;
use std::fs;
use std::time::{Duration, Instant};

use chip8::Chip8;

use minifb::{Key, Scale, Window, WindowOptions};

fn main() {
    let mut chip8 = Chip8::new();
    let mut buffer: Vec<u32> = vec![0; chip8::SCREEN_WIDTH * chip8::SCREEN_HEIGHT];
    let key_map: [(minifb::Key, usize); 16] = [
        (Key::Key1, 0x1),
        (Key::Key2, 0x2),
        (Key::Key3, 0x3),
        (Key::Key4, 0xC),
        (Key::Q, 0x4),
        (Key::W, 0x5),
        (Key::E, 0x6),
        (Key::R, 0xD),
        (Key::A, 0x7),
        (Key::S, 0x8),
        (Key::D, 0x9),
        (Key::F, 0xE),
        (Key::Z, 0xA),
        (Key::X, 0x0),
        (Key::C, 0xB),
        (Key::V, 0xF),
    ];

    let instructions: Vec<u8> = match fs::read("roms/Astro Dodge [Revival Studios, 2008].ch8") {
        Ok(data) => data,
        Err(e) => {
            panic!("Error: Failed to load ROM {}", e)
        }
    };

    chip8.load_rom(&instructions);

    let mut window = Window::new(
        "Chip8",
        chip8::SCREEN_WIDTH,
        chip8::SCREEN_HEIGHT,
        WindowOptions {
            borderless: false,
            title: true,
            resize: false,
            scale: Scale::X8,
            scale_mode: minifb::ScaleMode::AspectRatioStretch,
            topmost: false,
            transparency: false,
            none: false,
        },
    )
    .unwrap_or_else(|e| {
        panic!("Error: {}", e);
    });

    window.set_target_fps(60);
    let mut last_timer_update = Instant::now();

    while window.is_open() && !window.is_key_down(Key::Escape) {
        for (key, idx) in &key_map {
            let is_pressed = window.is_key_down(*key);
            chip8.set_key(*idx, is_pressed);
        }

        for _ in 0..12 {
            chip8.run_cycle();
        }

        if last_timer_update.elapsed() >= Duration::from_secs_f32(1.0 / 60.0) {
            if chip8.delay_timer > 0 {
                chip8.delay_timer -= 1;
            }
            if chip8.sound_timer > 0 {
                chip8.sound_timer -= 1;
            }
            last_timer_update = Instant::now();
        }

        let chip8_display = chip8.get_display();
        for (i, &pixel) in chip8_display.iter().enumerate() {
            buffer[i] = if pixel != 0 { 0x00FFFFFF } else { 0x00000000 };
        }

        window
            .update_with_buffer(&buffer, chip8::SCREEN_WIDTH, chip8::SCREEN_HEIGHT)
            .unwrap();
    }
}
