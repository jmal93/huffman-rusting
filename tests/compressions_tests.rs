use std::{
    fs::File, io::{BufReader, BufWriter, Read, Write}, path::{Path, PathBuf},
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

    compress(Path::new(input_file), Path::new(output_file))?;

    let compressed_file = File::open(output_file)?;
    let mut reader = TestBitReader::new(BufReader::new(compressed_file));

    // huffman tree
    assert_eq!(reader.read_bits(2)?, 0b0000_0001);
    assert_eq!(reader.read_byte()?, 0b0110_0001);
    assert_eq!(reader.read_bits(2)?, 0b0000_0001);
    assert_eq!(reader.read_byte()?, 0b0110_0011);
    assert_eq!(reader.read_bits(1)?, 0b0000_0001);
    assert_eq!(reader.read_byte()?, 0b0110_0010);

    for _ in 0..3 {
        assert_eq!(reader.read_bits(1)?, 0);
    }

    for _ in 0..2 {
        assert_eq!(reader.read_bits(2)?, 0b11);
    }

    assert_eq!(reader.read_bits(2)?, 0b10);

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

    compress(Path::new(input_file), Path::new(output_file))?;

    let compressed_file = File::open(output_file)?;
    let mut reader = TestBitReader::new(BufReader::new(compressed_file));

    //huffman tree
    assert_eq!(reader.read_bits(2)?, 0b01);
    assert_eq!(reader.read_byte()?, 0b0110_0110);
    assert_eq!(reader.read_bits(3)?, 0b001);
    assert_eq!(reader.read_byte()?, 0b0110_0011);
    assert_eq!(reader.read_bits(1)?, 0b1);
    assert_eq!(reader.read_byte()?, 0b0110_0100);
    assert_eq!(reader.read_bits(3)?, 0b001);
    assert_eq!(reader.read_byte()?, 0b0110_0001);
    assert_eq!(reader.read_bits(1)?, 0b1);
    assert_eq!(reader.read_byte()?, 0b0110_0010);
    assert_eq!(reader.read_bits(1)?, 0b1);
    assert_eq!(reader.read_byte()?, 0b0110_0101);

    // a
    for _ in 0..5 {
        assert_eq!(reader.read_bits(4)?, 0b1100);
    }

    // b
    for _ in 0..9 {
        assert_eq!(reader.read_bits(4)?, 0b1101);
    }

    // c
    for _ in 0..12 {
        assert_eq!(reader.read_bits(3)?, 0b100);
    }

    // d
    for _ in 0..13 {
        assert_eq!(reader.read_bits(3)?, 0b101);
    }

    // e
    for _ in 0..16 {
        assert_eq!(reader.read_bits(3)?, 0b111);
    }

    // f
    for _ in 0..45 {
        assert_eq!(reader.read_bits(1)?, 0b0);
    }

    Ok(())
}

fn write_byte_to_file<W: Write>(writer: &mut BufWriter<W>, byte: u8, num: u64) {
    for _ in 0..num {
        let _ = writer.write(&[byte]);
    }
    let _ = writer.flush();
}
