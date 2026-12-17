# Instructions

This is a short spec for each chip-8 instruction


### 00E0 - CLS

Clear the display


### 00EE - RET

return from a subroutine

this sets **PC** (program counter) to the top of the stack, 
and moves the **SP** (stack pointer) to the next one down


### 1nnn - JP _addr_

Interpreter sets the program counter to address nnn


### 2nnn - CALL _addr_

Calls the subroutine at nnn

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


