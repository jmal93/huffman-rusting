use std::io::{self, Write};

pub struct BitWriter<W: Write> {
    output: W,
    buffer: u8,
    bit_count: usize,
}

impl<W: Write> BitWriter<W> {
    pub fn new(output: W) -> Self {
        Self {
            output,
            buffer: 0,
            bit_count: 0
        }
    }

    pub fn write_bit(&mut self, bit: bool) -> io::Result<()> {
        if bit {
            self.buffer |= 1 << (7 - self.bit_count);
        }

        self.bit_count += 1;

        if self.bit_count == 8 {
            let _ = self.output.write_all(&[self.buffer]);

            self.buffer = 0;
            self.bit_count = 0;
        }

        Ok(())
    }

    pub fn write_byte(&mut self, byte: u8) -> io::Result<()> {
        for i in (0..8).rev() {
            self.write_bit((byte >> i) & 1 != 0)?;
        }

        Ok(())
    }

    pub fn finish(mut self) -> io::Result<W> {
        if self.bit_count > 0 {
            self.output.write_all(&[self.buffer])?;
        }

        self.output.flush()?;

        Ok(self.output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_write_bit() {
        let mut bit_writer = BitWriter::new(Vec::new());

        let _ = bit_writer.write_bit(true);
        let _ = bit_writer.write_bit(false);
        let _ = bit_writer.write_bit(true);

        assert_eq!(bit_writer.bit_count, 3);
        assert_eq!(bit_writer.buffer, 160);
    }

    #[test]
    fn test_write_byte() {
        let mut bit_writer = BitWriter::new(Vec::new());

        let _ = bit_writer.write_byte(0xF8);

        assert_eq!(bit_writer.bit_count, 0);
        assert_eq!(bit_writer.buffer, 0);
        assert_eq!(bit_writer.output.pop().unwrap(), 0xF8);
    }
}
