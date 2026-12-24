// chip-8 has 4kb of ram
//
// first 512 (0x200) is for the interpreter
// rest (0x200-0xFFF) is for program
//
/////////////////////
// Registers
/////////////////////
//
// there are 16 general 8-bit registers Vx where x is hex from 0 to F
//
// there is also a 16-bit register I usually used for memory addresses, meaning only the first 12
// bits are typically used.
//
// the VF register is not used by any program. It is a flag register for overflow operations.
//
// DT and ST two special purpose 8-bit ones for sound and delay timers.
//
// when these registers are above zeros, they are decremented 60 times per second
// 
// ST (Sound timer) will play a buzzing sound untill the counter is zero, whereas DT (Delay timer)
// will simply count down.
//
/////////////////////
// Pseudo-registers
/////////////////////
//
// these are not accessible to the program
//
// PC (program counter) is the address for the current instruction
//
// SP (stack pointer) can be 8 bit i guess and is used to point to the top of the stack.
//
// the stack is an array of 16 16-bit values, that store the address the interpreter should return
// to when finished with a subroutine
//
/////////////////////
// Instructions
/////////////////////
// 
// There are 36 chip-8 native instructions (+10 for super chip-48)
//
// Each instruction is 2 bytes long and are stored significant-first
//
// In memory, these are only at even addresses
//
// (if there are odd-byte sprites in ram, subsequent instructions should be padded to stay even)
//
// See INSTRUCTIONS.md for individual instructions
mod instructions;
use instructions::*;
use std::collections::HashMap;

struct Chip {
    memory: [u8; 4096], // system memory: program uses after 0x200
    
    v: [u8; 16],        // reg: general purpose v0-vF, vF reserved for interpreter.
    i: u16,             // reg: points to memory addresses
    
    // Program Counter (PC)
    pc: u16,             // pseudo reg: points to the address of the current instruction
   
    // Timer reg
    dt: u8,             // reg: (delay timer) decremented at 60hz until zero
    st: u8,             // reg: (sound timer) decremented at 60hz, but plays a sound while not zero
    
    // Stack
    sp: u8,             // pseudo reg: points to top of the stack
    stack: [u16; 16],   // memory: program stack.
    
    // This is a map representation of the keyboard where keys are keys and whether they are pressed
    // is a boolean, updated every frame
    keyboard: HashMap<u8, bool>, // keboard
}

fn main() {
    // TODO: graphics && sounds
    // TODO: keyboard input
    // 
    jump(100);
}
