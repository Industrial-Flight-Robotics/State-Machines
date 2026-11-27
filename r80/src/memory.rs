pub const MEMORY_SIZE: usize = 65536;

pub struct Memory {
    data: [u8; MEMORY_SIZE],
}

impl Memory {

    pub fn new() -> Memory {

        Memory {
            data: [0; MEMORY_SIZE],
        }
    }

    pub fn read_byte(&self, address: u16) -> u8 {
        self.data[address as usize]
    }

    pub fn write_byte(&mut self, address: u16, value: u8) {
        self.data[address as usize] = value;
    }

    pub fn read_word(&self, address: u16) -> u16 {

        let low = self.read_byte(address) as u16;

        let next_address = address.wrapping_add(1);

        let high = self.read_byte(next_address) as u16;

        (high << 8) | low
    }

    pub fn write_word(&mut self, address: u16, value: u16) {

        let low = (value & 0x00FF) as u8;
        let high = (value >> 8) as u8;


        self.write_byte(address, low);

        self.write_byte(address.wrapping_add(1), high);
    }

    pub fn dump(&self, start: u16, length: usize) {

        for i in 0..length {

            if i % 16 == 0 {

                let address = start.wrapping_add(i as u16);

                print!("\n{:04X}: ", address);
            }

            let address = start.wrapping_add(i as u16);

            let value = self.read_byte(address);

            print!("{:02X} ", value);
        }
        println!();
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_memory_read_write_byte() {

        let mut memory = Memory::new();

        memory.write_byte(0x1000, 0x42);

        assert_eq!(memory.read_byte(0x1000), 0x42);
    }

    #[test]
    fn test_memory_read_write_word() {

        let mut memory = Memory::new();

        memory.write_word(0x2000, 0x1234);

        assert_eq!(memory.read_byte(0x2000), 0x34);

        assert_eq!(memory.read_byte(0x2001), 0x12);

        assert_eq!(memory.read_word(0x2000), 0x1234);
    }

    #[test]
    fn test_address_wraparound() {

        let mut memory = Memory::new();

        memory.write_word(0xFFFF, 0x1234);

        assert_eq!(memory.read_byte(0xFFFF), 0x34);

        assert_eq!(memory.read_byte(0x0000), 0x12);
    }
}