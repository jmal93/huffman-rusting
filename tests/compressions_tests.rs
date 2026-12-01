use std::{
    fs::File,
    io::{BufReader, BufWriter, Read, Write},
    path::PathBuf,
};

use huffman::compress;

struct TestFiles {
    paths: Vec<PathBuf>,
}

impl Drop for TestFiles {
    fn drop(&mut self) {
        for path in &self.paths {
            let _ = std::fs::remove_file(path);
        }
    }
}

struct TestBitReader<R: Read> {
    input: R,
    buffer: u8,
    bits_remaining: u8,
}

impl<R: Read> TestBitReader<R> {
    fn new(input: R) -> Self {
        TestBitReader {
            input,
            buffer: 0,
            bits_remaining: 0,
        }
    }

    fn read_bit(&mut self) -> std::io::Result<bool> {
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

    fn read_byte(&mut self) -> std::io::Result<u8> {
        Ok(self.read_bits(8)?)
    }
}

#[test]
fn file_aaabbc() -> std::io::Result<()> {
    let input_file = "test_aaabbc.txt";
    let output_file = "test_aaabbc.huff";
    let _cleanup = TestFiles {
        paths: vec![PathBuf::from(input_file), PathBuf::from(output_file)],
    };
    let mut test_file = File::create(input_file)?;
    test_file.write_all(b"aaabbc")?;

    compress(input_file, output_file)?;

    let compressed_file = File::open(output_file)?;
    let mut reader = TestBitReader::new(BufReader::new(compressed_file));

    assert_eq!(reader.read_byte()?, 0b0001_1111);
    assert_eq!(reader.read_byte()?, 0 as u8);

    Ok(())
}

#[test]
fn big_file() -> std::io::Result<()> {
    let input_file = "test_big.txt";
    let output_file = "test_big.huff";
    let _cleanup = TestFiles {
        paths: vec![PathBuf::from(input_file), PathBuf::from(output_file)],
    };

    let test_file = File::create_new(input_file)?;
    let mut writer = BufWriter::new(test_file);

    write_byte_to_file(&mut writer, b'a', 5);
    write_byte_to_file(&mut writer, b'b', 9);
    write_byte_to_file(&mut writer, b'c', 12);
    write_byte_to_file(&mut writer, b'd', 13);
    write_byte_to_file(&mut writer, b'e', 16);
    write_byte_to_file(&mut writer, b'f', 45);

    compress(input_file, output_file)?;

    let compressed_file = File::open(output_file)?;
    let mut reader = TestBitReader::new(BufReader::new(compressed_file));

    // a
    for _ in 0..5 {
        assert_eq!(reader.read_bits(4)?, 0b0000_1100);
    }

    // b
    for _ in 0..9 {
        assert_eq!(reader.read_bits(4)?, 0b0000_1101);
    }

    // c
    for _ in 0..12 {
        assert_eq!(reader.read_bits(3)?, 0b0000_0100);
    }

    // d
    for _ in 0..13 {
        assert_eq!(reader.read_bits(3)?, 0b0000_0101);
    }

    // e
    for _ in 0..16 {
        assert_eq!(reader.read_bits(3)?, 0b0000_0111);
    }

    // f
    for _ in 0..45 {
        assert_eq!(reader.read_bits(1)?, 0b0000_0000);
    }

    Ok(())
}

fn write_byte_to_file<W: Write>(writer: &mut BufWriter<W>, byte: u8, num: u64) {
    for _ in 0..num {
        let _ = writer.write(&[byte]);
    }
    let _ = writer.flush();
}
