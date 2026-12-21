// 00E0 / CLS
pub fn clear_display() -> [[u8; 8]; 32]{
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
