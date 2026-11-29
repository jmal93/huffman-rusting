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
    let mut reader = BufReader::new(compressed_file);
    let mut buffer = [0u8; 1];

    reader.read(&mut buffer)?;
    assert_eq!(buffer[0], 0b0001_1111);
    reader.read(&mut buffer)?;
    assert_eq!(buffer[0], 0 as u8);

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
    let mut reader = BufReader::new(compressed_file);
    let mut buffer = [0u8; 1];

    // a
    for _ in 0..2 {
        reader.read(&mut buffer)?;
        assert_eq!(buffer[0], 0b1100_1100);
    }

    // b - a
    reader.read(&mut buffer)?;
    assert_eq!(buffer[0], 0b1100_1101);

    // b
    for _ in 0..4 {
        reader.read(&mut buffer)?;
        assert_eq!(buffer[0], 0b1101_1101);
    }

    // c
    reader.read(&mut buffer)?;
    assert_eq!(buffer[0], 0b1001_0010);
    reader.read(&mut buffer)?;
    assert_eq!(buffer[0], 0b0100_1001);
    reader.read(&mut buffer)?;
    assert_eq!(buffer[0], 0b0010_0100);
    reader.read(&mut buffer)?;
    assert_eq!(buffer[0], 0b1001_0010);

    // c - d
    reader.read(&mut buffer)?;
    assert_eq!(buffer[0], 0b0100_1011);

    // d
    reader.read(&mut buffer)?;
    assert_eq!(buffer[0], 0b0110_1101);
    reader.read(&mut buffer)?;
    assert_eq!(buffer[0], 0b1011_0110);
    reader.read(&mut buffer)?;
    assert_eq!(buffer[0], 0b1101_1011);
    reader.read(&mut buffer)?;
    assert_eq!(buffer[0], 0b0110_1101);

    // d - e
    reader.read(&mut buffer)?;
    assert_eq!(buffer[0], 0b1011_1111);

    // e
    for _ in 0..5 {
        reader.read(&mut buffer)?;
        assert_eq!(buffer[0], 0b1111_1111);
    }

    // e - f
    reader.read(&mut buffer)?;
    assert_eq!(buffer[0], 0b1110_0000);

    // f
    for _ in 0..5 {
        reader.read(&mut buffer)?;
        assert_eq!(buffer[0], 0b0000_0000);
    }

    Ok(())
}

fn write_byte_to_file<W: Write>(writer: &mut BufWriter<W>, byte: u8, num: u64) {
    for _ in 0..num {
        let _ = writer.write(&[byte]);
    }
    let _ = writer.flush();
}
