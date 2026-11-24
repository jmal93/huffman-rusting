pub struct BitWriter {
    bytes: Vec<u8>,
    bit_count: usize,
}

impl BitWriter {
    pub fn new() -> Self {
        Self {
            bytes: Vec::new(),
            bit_count: 0,
        }
    }

    pub fn write_bit(&mut self, bit: bool) {
        let offset = self.bit_count % 8;

        if offset == 0 {
            self.bytes.push(0);
        }

        if bit {
            let last = self.bytes.last_mut().unwrap();
            *last |= 1 << (7 - offset);
        }

        self.bit_count += 1;
    }

    pub fn write_byte(&mut self, byte: u8) {
        for i in (0..8).rev() {
            self.write_bit((byte >> i) & 1 != 0);
        }
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_write_bit() {
        let mut bit_writer = BitWriter::new();

        bit_writer.write_bit(true);
        bit_writer.write_bit(false);
        bit_writer.write_bit(true);

        assert_eq!(bit_writer.bit_count, 3);
        assert_eq!(bit_writer.bytes.len(), 1);
        assert_eq!(bit_writer.bytes[0], 160);
    }

    #[test]
    fn test_write_byte() {
        let mut bit_writer = BitWriter::new();

        bit_writer.write_byte(0xF8);

        assert_eq!(bit_writer.bit_count, 8);
        assert_eq!(bit_writer.bytes.len(), 1);
        assert_eq!(bit_writer.bytes[0], 0xF8);
    }
}
