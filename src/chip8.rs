use rand::{RngExt, rngs::ThreadRng};

use crate::instruction::Instruction;


const FONT_START_ADDR: usize = 0x050;
pub const ROM_0TH_RAM_INDEX: usize = 0x200;
pub const WIDTH: usize = 64;
pub const HEIGHT: usize = 32;

const DEFAULT_FONT: [u8; 80] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
    0x20, 0x60, 0x20, 0x20, 0x70, // 1
    0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
    0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
    0x90, 0x90, 0xF0, 0x10, 0x10, // 4
    0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
    0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
    0xF0, 0x10, 0x20, 0x40, 0x40, // 7
    0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
    0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
    0xF0, 0x90, 0xF0, 0x90, 0x90, // A
    0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
    0xF0, 0x80, 0x80, 0x80, 0xF0, // C
    0xE0, 0x90, 0x90, 0x90, 0xE0, // D
    0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
    0xF0, 0x80, 0xF0, 0x80, 0x80, // F
    ];
    
    fn opcode_family_name(opcode: u8) -> &'static str {
        match opcode {
            0x0 => "FAM: System",
            0x1 => "Jump",
            0x2 => "Call",
            0x3 => "Skip Equal Immediate",
            0x4 => "Skip Not Equal Immediate",
            0x5 => "Skip Equal Registers",
            0x6 => "Set Register",
            0x7 => "Add Immediate",
            0x8 => "FAM: Register Operations",
            0x9 => "Skip Not Equal Registers",
            0xA => "Set Index",
            0xD => "Draw",
            0xE => "FAM: Keyboard Operations",
            0xF => "FAM: Timer and Miscellaneous Operations",
            _ => "Unknown Opcode",
        }
    }

pub struct Chip8 {
    pub registers: [u8; 16],
    pub index_register: u16,
    pub program_counter: u16,
    pub stack: [u16; 16],
    pub stack_pointer: u16,
    pub delay_timer: u8,
    pub sound_timer: u8,
    pub graphics: [u8; 64 * 32],
    pub ram: [u8; 4096],
    pub keypad: [bool; 16],
    pub randomizer: ThreadRng,
}

impl Chip8 {
    pub fn new() -> Self {
        let mut ram: [u8; 4096] = [0; 4096];
        let font_end: usize = FONT_START_ADDR + DEFAULT_FONT.len();
        ram[FONT_START_ADDR..font_end]
            .copy_from_slice(&DEFAULT_FONT);

        let chip8 = Self {
            registers: [0; 16],
            index_register: 0,
            program_counter: ROM_0TH_RAM_INDEX as u16, // decimal 512. Everything before here is reserved for the os (and fonts)
            stack: [0; 16],
            stack_pointer: 0,
            delay_timer: 0,
            sound_timer: 0,
            graphics: [0; 64 * 32],
            ram: ram,
            keypad: [false; 16],
            randomizer: rand::rng(),
        };
        chip8
    }

    pub fn fetch_command(&mut self) -> u16 {
        let byte0: u16 = self.ram[self.program_counter as usize] as u16;
        let byte1: u16 = self.ram[(self.program_counter + 1) as usize] as u16;
        ((byte0) << 8) | (byte1)
        
    }

    pub fn run_command(&mut self, command: u16) -> () {
        let instruction: Instruction = Instruction::new(command);
        // println!("[EXECUTE] Op: 0x{:x} - X: 0x{:x} - Y: 0x{:x} - N: 0x{:x}", instruction.opcode, instruction.x, instruction.y, instruction.n);

        match instruction.opcode {
            0x0 => { // system family
                match instruction.nnn {
                    0x0E0 => { // clear the screen
                        self.graphics.fill(0);
                    },
                    0x0EE => { // return from a subroutine
                        self.stack_pointer -= 1;
                        self.program_counter = self.stack[self.stack_pointer as usize];
                    },
                    _ => {
                        println!("Unknown system operation: {:x}", instruction.instruction);
                    }
                }
            }
            0x1 => { // jump (i.e. set program counter), 1NNN
                self.program_counter = instruction.nnn;
            },
            0x2 => { // (call a subroutine) push program counter onto stack, then jump to NNN
                self.stack[self.stack_pointer as usize] = self.program_counter;
                self.stack_pointer += 1;
                self.program_counter = instruction.nnn;
            },
            0x3 => { // skip next line if regX == NN 
                if self.registers[instruction.x as usize] == instruction.nn {
                    self.program_counter += 2;
                }
            },
            0x4 => { // skip next line if regX != NN
                if self.registers[instruction.x as usize] != instruction.nn {
                    self.program_counter += 2;
                }
            },
            0x5 => { // skip next line if regX == regY
                if self.registers[instruction.x as usize] == self.registers[instruction.y as usize] {
                    self.program_counter += 2;
                }
            },
            0x6 => { // set register 6RNN
                self.registers[instruction.x as usize] = instruction.nn;
            },
            0x7 => { // add in place to register x, 7XNN
                let register: usize = instruction.x as usize;
                self.registers[register] = self.registers[register].wrapping_add(instruction.nn);
            },
            0x8 => { // register op family
                match instruction.n {
                    0x0 => { // set reg X to the value of reg Y, 8xy0
                        self.registers[instruction.x as usize] = self.registers[instruction.y as usize];
                    },
                    0x1 => { // bitwise or
                        self.registers[instruction.x as usize] = self.registers[instruction.x as usize] | self.registers[instruction.y as usize];
                    },
                    0x2 => { // bitwise and
                        self.registers[instruction.x as usize] = self.registers[instruction.x as usize] & self.registers[instruction.y as usize];
                    },
                    0x3 => { // bitwise xor
                        self.registers[instruction.x as usize] = self.registers[instruction.x as usize] ^ self.registers[instruction.y as usize];
                    },
                    0x4 => { // add registers x and y into register x, and set register 15 to 1 if it overflowed
                        let overflowed: bool;
                        (self.registers[instruction.x as usize], overflowed) = self.registers[instruction.x as usize].overflowing_add(
                            self.registers[instruction.y as usize]
                        );
                        self.registers[0xF] = overflowed as u8;
                    },
                    0x5 => { // subtract register y from register x into register x, and set register 15 to 1 if it underflowed
                        let overflowed: bool;
                        (self.registers[instruction.x as usize], overflowed) = self.registers[instruction.x as usize].overflowing_sub(
                            self.registers[instruction.y as usize]
                        );
                        self.registers[0xF] = !overflowed as u8;
                    },
                    0x6 => { // shift register x right by y into register x, and set register 15 to the former least significant bit
                        self.registers[0xF] = self.registers[instruction.x as usize] & 1;
                        self.registers[instruction.x as usize] = self.registers[instruction.x as usize] >> 1;
                    },
                    0x7 => { // subtract register x from register y into register x, and set register 15 to 1 if it underflowed
                        let overflowed: bool;
                        (self.registers[instruction.x as usize], overflowed) = self.registers[instruction.y as usize]
                                                                                    .overflowing_sub(self.registers[instruction.x as usize]);
                        self.registers[0xF] = !overflowed as u8;
                    },
                    0xE => { // shift register x right by y into register x, and set register 15 to the former least significant bit
                        self.registers[0xF] = (self.registers[instruction.x as usize] & 0x80) >> 7;
                        self.registers[instruction.x as usize] = (self.registers[instruction.x as usize] << 1) & 0xff;
                    },
                    _ => {
                        println!("Unimplemented subop code {:x} for family 8.", instruction.n);
                    }
                }
            },
            0x9 => { // if reg x != reg y, skip the next command
                if self.registers[instruction.x as usize] != self.registers[instruction.y as usize] {
                    self.program_counter += 2;
                }
            },
            0xA => { // set index register, ANNN
                self.index_register = instruction.nnn;
            },
            0xB => { // jump to NNN + reg0
                self.program_counter = instruction.nnn + self.registers[0] as u16;
            },
            0xC => { // set regX to a random number between 
                self.registers[instruction.x as usize] = self.randomizer.random_range(0..=255) & instruction.nn;
            }
            0xD => { // draw the sprite at the memory pointer at rX,rY on the screen, on collision it sets regF to 1; n is the sprite height from 1 to 15, and they are always 8px wide, 1 byte per row)
                self.registers[0xF] = 0;
                let start_y: u8 = self.registers[instruction.y as usize] % 32;
                let start_x: u8 = self.registers[instruction.x as usize] % 64;
                for line_offset in 0..instruction.n as u16 {
                    // each iteration is one row of the sprite to be drawn
                    if (start_y as u16 + line_offset) >= HEIGHT as u16 {
                        break;
                    }
                    
                    let cur_y = (start_y as u16 + line_offset) * 64;
                    
                    
                    let sprite_row = self.ram[(self.index_register + line_offset) as usize];
                    for px_offset in 0..8 {
                        let cur_x = start_x + px_offset;
                        if cur_x as u16 >= WIDTH as u16 {
                            break;
                        }
                        let cur_px = cur_y + cur_x as u16;
                        let left_bit: u8 = (sprite_row << px_offset) & 0x80;
                        let on_off = left_bit >> 7;
                        let collision = on_off & (self.graphics[cur_px as usize]);
                        if collision == 1 {
                            self.registers[0xF] = collision; 
                        }
                        self.graphics[cur_px as usize] ^= on_off;
                    }
                    
                }
            }
            0xE => { // keyboard family
                let subop = instruction.nn;
                match subop {
                    0x9E => { // skip next instruction if keypad[rX] IS pressed
                        if self.keypad[self.registers[instruction.x as usize] as usize] {
                            self.program_counter += 2;
                        }
                    },
                    0xA1 => { // skip next instruction if keypad[rX] NOT pressed
                        if !self.keypad[self.registers[instruction.x as usize] as usize] {
                            self.program_counter += 2;
                        }
                    },
                    _ => println!("Unknown subop for E family: 0x{:x}", subop)
                }
            },
            0xF => { // timer and misc family
                let subop = instruction.nn;
                match subop {
                    0x07 => {
                        self.registers[instruction.x as usize] = self.delay_timer;
                    },
                    0x0a => { // block for keyboard input at rX, continue once any key is pressed and write that key into rX
                        for index in 0..self.keypad.len() {
                            if self.keypad[index] {
                                self.registers[instruction.x as usize] = index as u8;
                                return
                            }
                        }
                        self.program_counter -= 2;
                    },
                    0x15 => {
                        self.delay_timer = self.registers[instruction.x as usize];
                    },
                    0x18 => {
                        self.sound_timer = self.registers[instruction.x as usize];
                    },
                    0x1e => {
                        self.index_register += self.registers[instruction.x as usize] as u16;
                    },
                    0x29 => { // point index_register to the letter sprite in the font
                        self.index_register = FONT_START_ADDR as u16 + (self.registers[instruction.x as usize] as u16 * 5);
                    },
                    0x33 => { // decode rX into a binary encoded decimal, so the decimal 563 would put 5 in I, 6 in I+1, and 3 in I+2
                        let val = self.registers[instruction.x as usize];
                        let index = self.index_register as usize;
                        self.ram[index] = val / 100;
                        self.ram[index + 1] = (val - ((val / 100) * 100)) / 10;
                        self.ram[index + 2] = val % 10;
                        
                    }
                    0x55 => { // save registers 0-vX into ram contiguously starting at I
                        for index in self.index_register..(self.index_register + (instruction.x + 1) as u16) {
                            self.ram[index as usize] = self.registers[(index - self.index_register) as usize];
                        }
                    }
                    0x65 => { // load registers 0-vX from ram contiguously starting at I
                        for index in self.index_register..(self.index_register + (instruction.x + 1) as u16) {
                             self.registers[(index - self.index_register) as usize] = self.ram[index as usize];
                        }
                    }
                    _ => println!("Unknown subop for F family: 0x{:x}", subop)
                }
            }
            _ => println!("Tried to run {}, but that's not a command?", opcode_family_name(instruction.opcode)),
        }
    }

    pub fn decrement_timers(&mut self) {
        if self.delay_timer > 0 {
            self.delay_timer -= 1;
        }
        if self.sound_timer > 0 {
            self.sound_timer -= 1;
        }
    }
}