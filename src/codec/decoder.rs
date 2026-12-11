use std::{
    fs::File,
    io::{BufReader, Read, Result, Write},
    path::Path,
};

use crate::{
    huffman::{
        code::{
            Code, build_hashmap_characters_code_from_huffman_tree,
            build_hashmap_code_characters_from_huffman_tree,
        },
        tree::Node,
    },
    io::bit_reader::BitReader,
};

pub fn decompress(input_path: &Path, output_path: &Path) -> Result<()> {
    let mut input_file_reader = BitReader::new(BufReader::new(File::open(input_path)?));
    unimplemented!()
}

fn read_serialized_huffman_tree<R: Read>(reader: &mut BitReader<R>) -> Result<Node> {
    let is_byte = reader.read_bit()?;

    if is_byte {
        let byte = reader.read_byte()?;

        Ok(Node::Leaf {
            byte: byte,
            weight: 0,
        })
    } else {
        let left_node = read_serialized_huffman_tree(reader)?;
        let right_node = read_serialized_huffman_tree(reader)?;

        Ok(Node::Internal {
            weight: 0,
            left: Box::new(left_node),
            right: Box::new(right_node),
        })
    }
}

fn read_compressed_bytes(
    reader: &mut BitReader<impl std::io::Read>,
    writer: &mut impl Write,
    node: &Node,
) -> Result<()> {
    let codes = build_hashmap_code_characters_from_huffman_tree(node);
    let mut buffer = [0u8; 8192];
    let mut bits = 0;

    loop {
        // bits = (bits << 1) | reader.read_bit().unwrap() as u8;
    }
}

#[cfg(test)]
mod tests {
    use crate::io::{bit_reader, bit_writer::BitWriter};

    use super::*;

    #[test]
    fn read_serialized_huffman_tree_test() {
        let mut buff = [0u8; 1024];
        {
            let mut bit_writer = BitWriter::new(&mut buff[..]);
            let _ = bit_writer.write_bit(false);
            let _ = bit_writer.write_bit(true);
            let _ = bit_writer.write_byte(b'a');
            let _ = bit_writer.write_bit(false);
            let _ = bit_writer.write_bit(true);
            let _ = bit_writer.write_byte(b'c');
            let _ = bit_writer.write_bit(true);
            let _ = bit_writer.write_byte(b'b');
            let _ = bit_writer.finish();
        }

        let mut bit_reader = BitReader::new(&buff[..]);
        let tree = read_serialized_huffman_tree(&mut bit_reader).unwrap();

        let (left, right) = as_internal(&tree);
        assert_leaf(left, b'a');

        let (left, right) = as_internal(right);
        assert_leaf(left, b'c');
        assert_leaf(right, b'b');
    }

    fn as_internal(node: &Node) -> (&Node, &Node) {
        match node {
            Node::Internal { left, right, .. } => (left, right),
            _ => panic!("internal node expected, found {:?}", node),
        }
    }

    fn assert_leaf(node: &Node, expected: u8) {
        match node {
            Node::Leaf { byte, .. } => assert_eq!(*byte, expected),
            _ => panic!("leaf node expected, found {:?}", node),
        }
    }

    #[test]
    fn read_compressed_bytes_test() {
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
        let buff = [0b0000_1110];
        let mut bit_reader = BitReader::new(&buff[..]);
        let mut vec: Vec<u8> = Vec::new();

        read_compressed_bytes(&mut bit_reader, &mut vec, &root);

        assert_eq!(vec.pop().unwrap(), b'c');
        assert_eq!(vec.pop().unwrap(), b'b');
        assert_eq!(vec.pop().unwrap(), b'a');
        assert_eq!(vec.pop().unwrap(), b'a');
        assert_eq!(vec.pop().unwrap(), b'a');
        assert_eq!(vec.pop().unwrap(), b'a');
    }
}
