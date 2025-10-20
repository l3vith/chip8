use rand::random;
use std::panic;

// System Constants
pub const MEMORY_SIZE: usize = 4096;
pub const NUM_REGISTERS: usize = 16;
pub const STACK_SIZE: usize = 16;
pub const SCREEN_WIDTH: usize = 64;
pub const SCREEN_HEIGHT: usize = 32;
pub const NUM_KEYS: usize = 16;

// System Registers
#[repr(u8)]
#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub enum Register {
    V0 = 0x0,
    V1 = 0x1,
    V2 = 0x2,
    V3 = 0x3,
    V4 = 0x4,
    V5 = 0x5,
    V6 = 0x6,
    V7 = 0x7,
    V8 = 0x8,
    V9 = 0x9,
    VA = 0xA,
    VB = 0xB,
    VC = 0xC,
    VD = 0xD,
    VE = 0xE,
    VF = 0xF,
}

// System Structure
pub struct Chip8 {
    memory: [u8; MEMORY_SIZE],
    v: [u8; NUM_REGISTERS],
    i: u16,
    pc: u16,
    s: [u16; STACK_SIZE],
    sp: u8,
    pub delay_timer: u8,
    pub sound_timer: u8,
    display: [u8; SCREEN_WIDTH * SCREEN_HEIGHT],
    keypad: [bool; NUM_KEYS],
}

impl Chip8 {
    pub fn new() -> Self {
        let mut chip8 = Chip8 {
            memory: [0; MEMORY_SIZE],
            v: [0; NUM_REGISTERS],
            i: 0,
            pc: 0x200,
            s: [0; STACK_SIZE],
            sp: 0,
            delay_timer: 0,
            sound_timer: 0,
            display: [0; SCREEN_WIDTH * SCREEN_HEIGHT],
            keypad: [false; NUM_KEYS],
        };
        chip8.load_fontset();
        chip8
    }

    fn load_fontset(&mut self) {
        const FONT_SET: [u8; 80] = [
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
        self.memory[0x50..(0x50 + FONT_SET.len())].copy_from_slice(&FONT_SET);
    }

    fn parse_opcode(opcode: u16) -> (u8, u8, u8, u8) {
        let n1 = ((opcode & 0xF000) >> 12) as u8;
        let n2 = ((opcode & 0x0F00) >> 8) as u8;
        let n3 = ((opcode & 0x00F0) >> 4) as u8;
        let n4 = (opcode & 0x000F) as u8;

        (n1, n2, n3, n4)
    }

    pub fn load_rom(&mut self, instruct: &[u8]) {
        self.memory[0x200..(0x200 + instruct.len())].copy_from_slice(instruct);
    }

    pub fn get_display(&self) -> &[u8] {
        &self.display
    }

    pub fn set_key(&mut self, key_index: usize, is_pressed: bool) {
        if key_index < NUM_KEYS {
            self.keypad[key_index] = is_pressed;
        }
    }

    pub fn run_cycle(&mut self) {
        let h_code = self.memory[self.pc as usize];
        let l_code = self.memory[(self.pc + 1) as usize];
        let opcode = ((h_code as u16) << 8) | (l_code as u16);

        let (n1, n2, n3, n4) = Self::parse_opcode(opcode);

        match (n1, n2, n3, n4) {
            (0x0, _, _, _) => match (n2, n3, n4) {
                (0x0, 0xE, 0x0) => {
                    self.display = [0; SCREEN_HEIGHT * SCREEN_WIDTH];
                    self.pc += 2;
                }
                (0x0, 0xE, 0xE) => {
                    self.sp -= 1;
                    self.pc = self.s[self.sp as usize];
                }
                (_, _, _) => panic!("Unknown Opcode!: 0x0"),
            },
            (0x1, _, _, _) => {
                self.pc = opcode & 0x0FFF;
            }
            (0x2, _, _, _) => {
                let return_address = self.pc + 2;
                self.s[self.sp as usize] = return_address;
                self.sp += 1;
                self.pc = opcode & 0x0FFF;
            }
            (0x3, _, _, _) => {
                if self.v[n2 as usize] == (opcode & 0x00FF) as u8 {
                    self.pc += 4;
                } else {
                    self.pc += 2;
                }
            }
            (0x4, _, _, _) => {
                if self.v[n2 as usize] != (opcode & 0x00FF) as u8 {
                    self.pc += 4;
                } else {
                    self.pc += 2;
                }
            }
            (0x5, _, _, _) => {
                self.pc += if self.v[n2 as usize] == self.v[n3 as usize] {
                    4
                } else {
                    2
                };
            }
            (0x6, _, _, _) => {
                self.v[n2 as usize] = (opcode & 0x00FF) as u8;
                self.pc += 2;
            }
            (0x7, _, _, _) => {
                self.v[n2 as usize] = self.v[n2 as usize].wrapping_add((opcode & 0x00FF) as u8);
                self.pc += 2;
            }
            (0x8, _, _, _) => match n4 {
                0x0 => {
                    self.v[n2 as usize] = self.v[n3 as usize];
                    self.pc += 2;
                }
                0x1 => {
                    self.v[n2 as usize] = self.v[n2 as usize] | self.v[n3 as usize];
                    self.pc += 2;
                }
                0x2 => {
                    self.v[n2 as usize] = self.v[n2 as usize] & self.v[n3 as usize];
                    self.pc += 2;
                }
                0x3 => {
                    self.v[n2 as usize] = self.v[n2 as usize] ^ self.v[n3 as usize];
                    self.pc += 2;
                }
                0x4 => {
                    let (result, overflow) =
                        self.v[n2 as usize].overflowing_add(self.v[n3 as usize]);
                    if overflow {
                        self.v[Register::VF as usize] = 1;
                    } else {
                        self.v[Register::VF as usize] = 0;
                    }

                    self.v[n2 as usize] = result;
                    self.pc += 2;
                }
                0x5 => {
                    self.v[Register::VF as usize] = if self.v[n2 as usize] >= self.v[n3 as usize] {
                        1
                    } else {
                        0
                    };
                    self.v[n2 as usize] = self.v[n2 as usize].wrapping_sub(self.v[n3 as usize]);
                    self.pc += 2;
                }
                0x6 => {
                    self.v[Register::VF as usize] = if (self.v[n2 as usize] & 0x01) == 1 {
                        1
                    } else {
                        0
                    };
                    self.v[n2 as usize] >>= 1;
                    self.pc += 2;
                }
                0x7 => {
                    self.v[Register::VF as usize] = if self.v[n3 as usize] >= self.v[n2 as usize] {
                        1
                    } else {
                        0
                    };
                    self.v[n2 as usize] = self.v[n3 as usize].wrapping_sub(self.v[n2 as usize]);
                    self.pc += 2;
                }
                0xE => {
                    self.v[Register::VF as usize] = (self.v[n2 as usize] >> 7) & 1;
                    self.v[n2 as usize] <<= 1;
                    self.pc += 2;
                }
                _ => panic!("Unknown Opcode!: {:#X}", opcode),
            },
            (0x9, _, _, _) => {
                self.pc += if self.v[n2 as usize] != self.v[n3 as usize] {
                    4
                } else {
                    2
                };
            }
            (0xA, _, _, _) => {
                self.i = opcode & 0x0FFF;
                self.pc += 2;
            }
            (0xB, _, _, _) => {
                self.pc = (opcode & 0x0FFF) + self.v[Register::V0 as usize] as u16;
            }
            (0xC, _, _, _) => {
                self.v[n2 as usize] = random::<u8>() & (opcode & 0x00FF) as u8;
                self.pc += 2;
            }
            (0xD, _, _, _) => {
                let x = self.v[n2 as usize];
                let y = self.v[n3 as usize];
                let height = n4;

                self.v[Register::VF as usize] = 0;
                for row in 0..height {
                    let data = self.memory[self.i as usize + row as usize];
                    for pixel in 0..8 {
                        let x_coord = (x as u16 + pixel as u16) % SCREEN_WIDTH as u16;
                        let y_coord = (y as u16 + row as u16) % SCREEN_HEIGHT as u16;
                        let idx = (y_coord * SCREEN_WIDTH as u16) + x_coord;

                        if (data & (0x80 >> pixel)) != 0 {
                            if self.display[idx as usize] == 1 {
                                self.v[Register::VF as usize] = 1;
                            }
                            self.display[idx as usize] ^= 1;
                        }
                    }
                }

                self.pc += 2;
            }
            (0xE, _, n3, n4) => match (n3, n4) {
                (0x9, 0xE) => {
                    if self.keypad[self.v[n2 as usize] as usize] {
                        self.pc += 4;
                    } else {
                        self.pc += 2;
                    }
                }
                (0xA, 0x1) => {
                    if !self.keypad[self.v[n2 as usize] as usize] {
                        self.pc += 4;
                    } else {
                        self.pc += 2;
                    }
                }
                _ => panic!("Unknown Opcode!: {:#X}", opcode),
            },
            (0xF, _, n3, n4) => match n3 {
                0x0 => match n4 {
                    0x7 => {
                        self.v[n2 as usize] = self.delay_timer;
                        self.pc += 2;
                    }
                    0xA => {
                        for (i, key) in self.keypad.iter().enumerate() {
                            if *key {
                                self.v[n2 as usize] = i as u8;
                                self.pc += 2;
                                break;
                            }
                        }
                    }
                    _ => panic!("Unknown Opcode!: {:#X}", opcode),
                },
                0x1 => match n4 {
                    0xE => {
                        self.i = self.i.wrapping_add(self.v[n2 as usize] as u16);
                        self.pc += 2;
                    }
                    0x5 => {
                        self.delay_timer = self.v[n2 as usize];
                        self.pc += 2;
                    }
                    0x8 => {
                        self.sound_timer = self.v[n2 as usize];
                        self.pc += 2;
                    }
                    _ => panic!("Unknown Opcode!: {:#X}", opcode),
                },
                0x2 => {
                    self.i = 0x50 + self.v[n2 as usize] as u16 * 5;
                    self.pc += 2;
                }
                0x3 => {
                    self.memory[self.i as usize] = self.v[n2 as usize] / 100;
                    self.memory[self.i as usize + 1] = (self.v[n2 as usize] % 100) / 10;
                    self.memory[self.i as usize + 2] = self.v[n2 as usize] % 10;
                    self.pc += 2;
                }
                0x5 => {
                    for reg in 0..=n2 {
                        self.memory[self.i as usize + reg as usize] = self.v[reg as usize];
                    }
                    self.pc += 2;
                }
                0x6 => {
                    for reg in 0..=n2 {
                        self.v[reg as usize] = self.memory[self.i as usize + reg as usize];
                    }
                    self.pc += 2;
                }
                _ => panic!("Unknown Opcode!: {:#X}", opcode),
            },
            (_, _, _, _) => {
                panic!("Unknown Opcode!: {:#X}", opcode);
            }
        }
    }
}
