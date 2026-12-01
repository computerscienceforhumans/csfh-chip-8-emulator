pub struct Instruction {
    pub instruction: u16,
    pub opcode: u8,
    pub x: u8,
    pub y: u8,
    pub n: u8,
    pub nn: u8,
    pub nnn: u16
}

impl Instruction {
    pub fn new(instruct: u16) -> Self {
        Instruction {
            instruction: instruct,
            opcode: (instruct >> 12) as u8,
            x: ((instruct >> 8) & 0x000f) as u8,
            y: ((instruct >> 4) & 0x000f) as u8,
            n: (instruct & 0x000f) as u8,
            nn: (instruct & 0x00ff) as u8,
            nnn: instruct & 0x0fff,
        }
    }
}