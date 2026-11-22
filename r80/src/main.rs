
mod r80;
mod memory;

use r80::R80;
use memory::Memory;


fn main() {

    println!("8080 / Z80 Emulator");
    println!("-------------------");

    let cpu = R80::new();

    let mut memory = Memory::new();

    // A small 8080 machine-code program

    memory.write_byte(0x0100, 0x3E);
    memory.write_byte(0x0101, 0x42);

    memory.write_byte(0x0102, 0x06);
    memory.write_byte(0x0103, 0x10);

    memory.write_byte(0x0104, 0x80);
    memory.write_byte(0x0105, 0x76);

    println!("Memory Dump:");

    memory.dump(0x0100, 32);

    println!();

    cpu.dump();
}