
mod r80;
mod memory;

use r80::R80;
use memory::Memory;


fn main() {

    let mut cpu = R80::new();

    let mut memory = Memory::new();

    // LXI H,2000H
    cpu.set_hl(0x2000);

    // MVI M,42H
    memory.write(cpu.get_HL(), 0x42);

    // MOV A,M
    cpu.a = memory.read_word(cpu.get_HL());

    println!("H  = {:02X}", cpu.h);
    println!("L  = {:02X}", cpu.l);
    println!("HL = {:04X}", cpu.get_HL());

    println!("Memory[2000] = {:02X}",
        memory.read_byte(0x2000));

    println!("A = {:02X}", cpu.a);
}