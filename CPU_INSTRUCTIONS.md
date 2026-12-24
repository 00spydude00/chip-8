# Instructions

This is a short spec for each chip-8 instruction


### 00E0 - CLS

Clear the display


### 00EE - RET

return from a subroutine

this sets **PC** (program counter) to the top of the stack, 
and moves the **SP** (stack pointer) to the next one down


### 1nnn - JP _addr_

Interpreter sets the program counter to address *nnn*


### 2nnn - CALL _addr_

Calls the subroutine at *nnn*

increment the stack pointer, then puts **PC**'s value to the top of the stack. 

**PC** is then set to *nnn*


### 3xkk - SE Vx, byte

skip next instruction if **Vx** == *kk*

skipping is done by incrementing PC


### 4xkk - SNE Vx, byte

skip next instruction if **Vx** != *kk*


### 5xy0 - SE Vx, Vy

skip next instruction if **Vx** == **Vy**


### 6xkk - LD Vx, byte

sets **Vx** to kk


### 7xkk - ADD Vx, byte

**Vx** += kk


### 8xy0 - LD Vx, Vy

sets **Vx** to **Vy**


### 8xy1 - OR Vx, Vy

sets **Vx** to the result of bitwise **Vx** | **Vy**

for every bit in **Vx**, **Vy**, if either are 1, the result in **Vx** is one. Zero otherwise.


### 8xy2 - AND Vx, Vy

sets **Vx** to the result of bitwise **Vx** & **Vy**


### 8xy3 - XOR Vx, Vy

sets **Vx** to the result of bitwise **Vx** XOR **Vy**


### 8xy4 - ADD Vx, Vy

sets **Vx** to **Vx** + **Vy**, sets **VF** to carry.

if the result is greater than 255 (8 bits), **VF** is set to 1, otherwise zero 


### 8xy5 - SUB Vx, Vy

sets **Vx** to **Vx** - **Vy**, sets **VF** to NOT borrow

if **Vx** > **Vy**, then **VF** is set to 1, otherwise 0.


### 8xy6 - SHR Vx {, Vy}

sets **Vx** to **Vx** SHR 1 (shift right)

if the least significant bit of **Vx** is 1, then **VF** is set to 1, otherwise 0. then, **Vx** is divided by 2.


### 8xy7 - SUBN Vx, Vy

sets **Vx** to **Vy** - **Vx** 

if **Vy** > **Vx**, then **VF** is set to 1, otherwise 0.


### 8xyE - SHL Vx {, Vy}

sets **Vx** to **Vx** SHL 1 (shift left)

if the most significant bit is 1, it is given to VF, then VX is multiplied by two


### 9xy0 - SNE Vx, Vy

Skip Next Instruction if **Vx** != **Vy** (**pc** increased by two)


### Annn - LD I, addr

Loads the given *addr* into **I**


### Bnnn - JP V0, addr

Jump to location *nnn* + **V0**

**PC** is set to *addr* + **V0**


### Cxkk - RND Vx, byte

sets **Vx** to *kk* ANDed with a random byte

interpreter generates a random number from 0-255, and performs a bitwise and on *kk*


### Dxyn - DRW Vx, Vy, nibble

Starting at location **I**, interpreter reads **n** bytes and adds them as 
a sprite to coordinates **Vx** and **Vy**, and **VF** is set to collision

Sprites are XORed onto the existing screen, so perform an XOR with 
the display buffer and a new display buffer with just the new sprite


### Ex9E - SKP Vx

Skip next instruction if key with value **Vx** is pressed (PC increased by 2)


### ExA1 - SKNP Vx

Skip next instruction if key with value **Vx** is *NOT* pressed


### Fx07 - LD Vx, DT

sets **Vx** to **DT** (delay timer)


### Fx0A - LD Vx, K

wait for key press, store the value in **Vx**


### Fx15 - LD DT, Vx

sets **DT** (delay timer) to **Vx**


### Fx18 - LD ST, Vx

sets **ST** (sound timer) to **Vx**


### Fx1E - ADD I, Vx

sets **I** to **I** + **Vx**


### Fx29 - LD F, Vx

sets **I** to the location of sprite for digit **Vx**

**I** is set to the location for the hexadecimal sprite corresponding to the value of **Vx**.


### Fx33 - LD B, Vx

Stores the 100's digit of **Vx** in **I**, ten's in **I** + 1, one's in **I** + 2


### Fx55 - LD {I} , Vx

Store registers **V0** through **Vx** starting at **I**


### Fx65 - LD Vx, {I}

Read registers **V0** through **Vx** from memory starting at **I** and loads memory values to those registers.
