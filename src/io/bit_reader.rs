use std::io::Read;

pub struct BitReader<R: Read> {
    input: R,
    buffer: u8,
    bits_remaining: u8,
}

impl<R: Read> BitReader<R> {
    pub fn new(input: R) -> Self {
        BitReader {
            input,
            buffer: 0,
            bits_remaining: 0,
        }
    }

    pub fn read_bit(&mut self) -> std::io::Result<bool> {
        if self.bits_remaining == 0 {
            let mut byte = [0u8; 1];

            self.input.read_exact(&mut byte)?;

            self.buffer = byte[0];
            self.bits_remaining = 8;
        }

        self.bits_remaining -= 1;

        Ok((self.buffer >> self.bits_remaining) & 1 != 0)
    }

    fn read_bits(&mut self, num: usize) -> std::io::Result<u8> {
        let mut byte = 0u8;

        for _ in 0..num {
            byte = (byte << 1) | u8::from(self.read_bit()?);
        }

        Ok(byte)
    }

    pub fn read_byte(&mut self) -> std::io::Result<u8> {
        Ok(self.read_bits(8)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_bit() {
        let bytes: &[u8] = [0b1010_0000].as_slice();

        let mut reader = BitReader::new(bytes);

        assert_eq!(reader.read_bit().unwrap(), true);
        assert_eq!(reader.read_bit().unwrap(), false);
        assert_eq!(reader.read_bit().unwrap(), true);
        assert_eq!(reader.read_bit().unwrap(), false);
    }

    #[test]
    fn read_bits() {
        let bytes: &[u8] = [0b1010_0000].as_slice();

        let mut reader = BitReader::new(bytes);

        assert_eq!(reader.read_bits(4).unwrap(), 0b0000_1010);
    }

    #[test]
    fn read_byte() {
        let bytes: &[u8] = [0b1010_0000].as_slice();

        let mut reader = BitReader::new(bytes);

        assert_eq!(reader.read_byte().unwrap(), 0b1010_0000);
    }
}
