mod instruction;
mod chip8;

use std::env;

use minifb::{Key, Window, WindowOptions};

use crate::chip8::{Chip8, HEIGHT, WIDTH, ROM_0TH_RAM_INDEX };

const FPS: usize = 60;
const INSTRUCTIONS_PER_SECOND: usize = 700;
const DEFAULT_ROM_PATH: &str = "roms/pong_1player.ch8";

const KEY_NAMES: [Key; 16] = [Key::Key0, Key::Key1, Key::Key2, Key::Key3, Key::Key4, Key::Key5, Key::Key6, Key::Key7, Key::Key8, Key::Key9, Key::A, Key::B, Key::C, Key::D, Key::E, Key::F];

fn main() {
    let mut rom_path: &str = DEFAULT_ROM_PATH.into();
    let args: Vec<String> = env::args().collect();
    if args.len() > 1 {
        rom_path = &*args[1];
    }
    
    let mut chip: Chip8 = Chip8::new();
    let rom: Vec<u8> = get_rom_binary(rom_path.into());
    load_rom_to_ram(&mut chip, rom);
    
    
    let window = make_game_window();
    run_game_loop(chip, window);
}




fn run_game_loop(mut chip: Chip8, mut window: Window) {
    let mut screen_buffer: Vec<u32> = vec![0; WIDTH*HEIGHT];
    while window.is_open() && !window.is_key_down(Key::Escape) {
        for key_index in 0..KEY_NAMES.len() {
            chip.keypad[key_index] = window.is_key_down(KEY_NAMES[key_index]);
        }

        for _ in 0..(INSTRUCTIONS_PER_SECOND/FPS) {
            let command: u16 = chip.fetch_command();
            chip.program_counter += 2;

            chip.run_command(command);
        
        }
        screen_buffer = bool_px_to_color_px(chip.graphics);
    
        chip.decrement_timers();

        window.update_with_buffer(&screen_buffer, WIDTH, HEIGHT).unwrap();
    }
}

fn load_rom_to_ram(chip: &mut Chip8, rom: Vec<u8>) {
    for (index, value) in rom.iter().enumerate() {
        chip.ram[ROM_0TH_RAM_INDEX + index] = *value;
    }
}

fn make_game_window() -> Window {
    let mut window = Window::new(
        "CHIP-8 Emulator",
        WIDTH * 10,
        HEIGHT * 10,
        WindowOptions::default(),
    ).unwrap_or_else(|err: minifb::Error| {
        panic!("Failed to open window: {}", err);
    });
    window.set_target_fps(FPS);
    window
    }


fn get_rom_binary(filepath: &str) -> Vec<u8> {
    std::fs::read(filepath).expect(&format!("Couldn't read the rom at '{}'", filepath))
}

fn bool_px_to_color_px(graphics: [u8; 64 * 32]) -> Vec<u32> {
    let mut color_px: Vec<u32> = vec![];
    for bool_px in graphics {
        color_px.push((bool_px as u32) * 0xffff);
    }
    color_px
}