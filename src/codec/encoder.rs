use std::{
    fs::File,
    io::{BufReader, BufWriter, Read, Result, Seek, Write},
    path::Path,
};

use crate::{
    huffman::{
        code::build_hashmap_characters_code_from_huffman_tree,
        tree::{Node, build_huffman_tree, count_frequencies},
    },
    io::bit_writer::BitWriter,
};

pub fn compress(input_path: &Path, output_path: &Path) -> Result<()> {
    let mut input_file_reader = BufReader::new(File::open(input_path)?);
    let mut output_file_writer = BitWriter::new(BufWriter::new(File::create(output_path)?));

    let frequencies = count_frequencies(&mut input_file_reader)?;
    let tree = build_huffman_tree(frequencies).unwrap();

    input_file_reader.rewind()?;

    write_serialized_huffman_tree(&mut output_file_writer, &tree)?;

    write_compressed_bytes(&mut input_file_reader, &mut output_file_writer, &tree)?;

    output_file_writer.finish()?;
    Ok(())
}

fn write_serialized_huffman_tree<W: Write>(writer: &mut BitWriter<W>, node: &Node) -> Result<()> {
    match node {
        Node::Leaf { byte, .. } => {
            writer.write_bit(true)?;
            writer.write_byte(*byte)?;
        }

        Node::Internal { left, right, .. } => {
            let _ = writer.write_bit(false);

            let _ = write_serialized_huffman_tree(writer, left);
            let _ = write_serialized_huffman_tree(writer, right);
        }
    }

    Ok(())
}

fn write_compressed_bytes(
    reader: &mut impl Read,
    writer: &mut BitWriter<impl std::io::Write>,
    root: &Node,
) -> Result<()> {
    let codes = build_hashmap_characters_code_from_huffman_tree(root);
    let mut buffer = [0u8; 8192];

    loop {
        let n = reader.read(&mut buffer)?;

        if n == 0 {
            break;
        }

        for &byte in &buffer[..n] {
            let code = &codes[&byte];

            for i in (0..code.get_len()).rev() {
                let bit = ((code.get_bits() >> i) & 1) != 0;
                writer.write_bit(bit)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serialize_huffman_tree() {
        let node_a = Node::Leaf {
            byte: b'a',
            weight: 3,
        };
        let node_b = Node::Leaf {
            byte: b'b',
            weight: 2,
        };
        let node_c = Node::Leaf {
            byte: b'c',
            weight: 1,
        };
        let root = Node::Internal {
            weight: 6,
            left: Box::new(node_a),
            right: Box::new(Node::Internal {
                weight: 3,
                left: Box::new(node_c),
                right: Box::new(node_b),
            }),
        };
        let mut bit_writer = BitWriter::new(Vec::new());

        let _ = write_serialized_huffman_tree(&mut bit_writer, &root);
        let bytes_vec = bit_writer.finish().unwrap();

        // 29 bits
        assert_eq!(bytes_vec.len(), 4);
        assert_eq!(bytes_vec.last().unwrap() << 5, 0);
    }
}
