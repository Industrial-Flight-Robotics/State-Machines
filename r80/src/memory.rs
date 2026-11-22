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

      
        println!("Read word at address {}: {}", address, low);
        println!("Read word at address {}: {}", next_address, high);
        println!("Read word at address {}: {}", address, (high << 8) | low);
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