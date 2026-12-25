use std::collections::HashMap;
use rand::RngExt;

// For more information see CPU_INSTRUCTIONS.md
// or: http://devernay.free.fr/hacks/chip8/C8TECH10.HTM#8xyE
// 00E0 / CLS
pub fn clear_display() -> [[u8; 8]; 32] {
    let display_buffer:  [[u8; 8]; 32] = [[0;8]; 32];
    display_buffer
}

// 00EE / RET
// returns tuple to be assigned to (pc, sp)
pub fn return_from_subroutine(_pc: u16, sp: u16) -> (u16, u16) {
    let pc_new = sp;
    let sp_new = sp - 1;
    (pc_new, sp_new)
}

// 1nnn / JP addr
// assined to pc
pub fn jump(addr: u16) -> u16 {
    addr
}

// 2nnn / CALL addr
// assigned to pc
pub fn call(stack: [u16; 16], pc: u16, sp: u16, addr: u16) -> ([u16; 16], u16, u16) {
    let mut stack_new = stack;
    stack_new[sp as usize] = pc;
    let pc_new = addr;
    let sp_new = sp + 1;
    (stack_new, pc_new, sp_new)
}

// 3xkk / SE x byte
// assigned to pc
pub fn skip_if_register_equal(v: [u8; 16], reg: u8, byte: u8, pc: u16) -> u16 {
    if v[reg as usize] == byte {
        let pc_new = pc + 1;
        return pc_new;
    }
    pc
}

// 4xkk / SNE x byte
// assigned to pc
pub fn skip_if_register_not_equal(v: [u8; 16], reg: u8, byte: u8, pc: u16) -> u16 {
    if v[reg as usize] != byte {
        let pc_new = pc + 1;
        return pc_new;
    }
    pc
}

// 5xy0
// assigned to pc
pub fn skip_if_equal_registers(v: [u8; 16], reg1: u8, reg2: u8, pc: u16) -> u16 {
    if v[reg1 as usize] != v[reg2 as usize] {
        let pc_new = pc + 1;
        return pc_new;
    }
    pc
}

// 6xkk
// assigned to v
pub fn set_to_reg(v: [u8; 16], reg: u8, byte: u8) -> [u8; 16] {
    let mut v_new: [u8; 16] = v;
    v_new[reg as usize] = byte;
    v_new
}

// 7xkk
// assigned to v
pub fn add_to_reg(v: [u8; 16], reg: u8, byte: u8) -> [u8; 16] {
    let mut v_new: [u8; 16] = v;
    v_new[reg as usize] += byte;
    v_new
}

// 8xy0
// assigned to v
pub fn assign_reg_y_to_x(v: [u8; 16], reg1: u8, reg2: u8) -> [u8; 16] {
    let mut v_new: [u8; 16] = v;
    v_new[reg1 as usize] = v[reg2 as usize];
    v_new
}

// 8xy1
// assigned to v
pub fn or_reg_x_y(v: [u8; 16], reg1: u8, reg2: u8) -> [u8; 16] {
    let mut v_new: [u8; 16] = v;
    v_new[reg1 as usize] |= v[reg2 as usize];
    v_new
}

// 8xy2
// assigned to v
pub fn and_reg_x_y(v: [u8; 16], reg1: u8, reg2: u8) -> [u8; 16] {
    let mut v_new: [u8; 16] = v;
    v_new[reg1 as usize] &= v[reg2 as usize];
    v_new
}

// 8xy3
// assigned to v
pub fn xor_reg_x_y(v: [u8; 16], reg1: u8, reg2: u8) -> [u8; 16] {
    let mut v_new: [u8; 16] = v;
    v_new[reg1 as usize] ^= v[reg2 as usize];
    v_new
}

// 8xy4
// assigned to v
pub fn add_reg_x_y(v: [u8; 16], reg1: u8, reg2: u8) -> [u8; 16] {
    let mut v_new: [u8; 16] = v;
    let total: u16 = (v[reg1 as usize] + v[reg2 as usize]).into();
    v_new[reg1 as usize] += v[reg2 as usize];
    if total > 255 {
        v_new[0xF_usize] = 1;
    } else {
        v_new[0xF_usize] = 0;
    }
    v_new
}

// 8xy5
// assigned to v
pub fn sub_reg_x_minus_y(v: [u8; 16], reg1: u8, reg2: u8) -> [u8; 16] {
    let mut v_new: [u8; 16] = v;
    if v[reg1 as usize] > v[reg2 as usize] {
        v_new[0xF_usize] = 1;
    } else {
        v_new[0xF_usize] = 0;
    }
    v_new[reg1 as usize] -= v[reg2 as usize];
    v_new
}

// 8xy6
// assigned to v
pub fn shift_right_reg_x(v: [u8; 16], reg1: u8, _reg2: u8) -> [u8; 16] {
    let mut v_new: [u8; 16] = v;
    v_new[0xF_usize] = v_new[reg1 as usize] % 2;
    v_new[reg1 as usize] >>= 1;
    v_new
}

// 8xy7
// assigned to v
pub fn sub_reg_y_minus_x(v: [u8; 16], reg1: u8, reg2: u8) -> [u8; 16] {
    let mut v_new: [u8; 16] = v;
    if v[reg1 as usize] < v[reg2 as usize] {
        v_new[0xF_usize] = 1;
    } else {
        v_new[0xF_usize] = 0;
    }
    v_new[reg1 as usize] = v[reg2 as usize] - v[reg1 as usize];
    v_new
}

// 8xyE
// assigned to v
pub fn shift_left_reg_x(v: [u8; 16], reg1: u8, _reg2: u8) -> [u8; 16] {
    let mut v_new: [u8; 16] = v;
    if v_new[reg1 as usize] >= 128 {
        v_new[0xF_usize] = 1;
    } else {
        v_new[0xF_usize] = 0;
    }
    v_new[reg1 as usize] <<= 1;
    v_new
}

// 9xy0
// assigned to pc
pub fn skip_inst_if_x_not_y(v: [u8; 16], reg1: u8, reg2: u8, pc: u16) -> u16 {
    let mut pc_new: u16 = pc;
    if v[reg1 as usize] == v[reg2 as usize] {
        pc_new += 2;
    }
    pc_new
}

// Annn
// assigned to I
pub fn load_to_i(addr: u16) -> u16{
    addr
}

// Bnnn
// assigned to pc
pub fn jump_plus_v_zero(v: [u8; 16], addr: u16) -> u16 {
    let pc_new: u16 = v[0] as u16 + addr;
    pc_new
}

// Cxkk
// assigned to v
pub fn reg_x_rand_byte(v: [u8; 16], reg: u8, byte: u8) -> [u8; 16] {
    let mut r = rand::rng();
    let mut v_new = v;
    v_new[reg as usize] = r.random_range(0..=255) & byte;
    v_new
}

// Dxyn

// Ex9E
// assigned to pc
pub fn skip_pressed_reg_x(v: [u8; 16], reg: u8, pc: u16, keyboard: HashMap<u8, bool>) -> u16 {
    let mut pc_new = pc;
    let key = keyboard.get(&v[reg as usize]);
    if key.is_some_and(|key| *key) {
        pc_new += 2;
    }
    pc_new
}

// ExA1
// assigned to pc
pub fn skip_not_pressed_reg_x(v: [u8; 16], reg: u8, pc: u16, keyboard: HashMap<u8, bool>) -> u16 {
    let mut pc_new = pc;
    let key = keyboard.get(&v[reg as usize]);
    if key.is_some_and(|key| !*key) {
        pc_new += 2;
    }
    pc_new
}

// Fx07
// assigned to v
pub fn set_vx_to_dt(v: [u8; 16], reg: u8, dt: u8) -> [u8; 16] {
    let mut v_new = v;
    v_new[reg as usize] = dt;
    v_new
}

// Fx0A

// Fx15
// assigned to DT
pub fn set_dt_to_vx(v: [u8; 16], reg: u8) -> u8 {
    v[reg as usize]
}


// Fx18
// assigned to ST
pub fn set_st_to_vx(v: [u8; 16], reg: u8) -> u8 {
    v[reg as usize]
}

// Fx1E
// assigned to I
pub fn add_i_vx(v: [u8; 16], reg: u8, i: u16) -> u16 {
    v[reg as usize] as u16 + i
}

// Fx29
// Fx33
// Fx55
// Fx65
