use std::{
    collections::HashMap, fs::{File, exists, read_to_string}, io::{self, BufReader, BufWriter, Read}, process::exit
};

use min_heap::MinHeap;

mod huffman_tree_structure;
use huffman_tree_structure::Node;

mod bit_writer;
use bit_writer::BitWriter;

pub struct Code {
    bits: u64,
    len: u8,
}

pub fn parse_args(args: &Vec<String>) -> &str {
    if args.len() < 2 {
        println!("Input the filepath");
        exit(2);
    }

    &args[1]
}

pub fn get_file_contents(path: &str) -> String {
    if !exists(path).unwrap() {
        println!("File does not exists");
        exit(2);
    }

    read_to_string(path).unwrap()
}

fn count_frequencies(path: &str) -> io::Result<MinHeap<Node>> {
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);

    let mut frequencies = [0u64; 256];
    let mut buffer = [0u8; 8192];

    loop {
        let bytes_read = reader.read(&mut buffer)?;

        if bytes_read == 0 {
            break;
        }

        for &byte in &buffer[..bytes_read] {
            frequencies[byte as usize] += 1;
        }
    }

    let mut heap = MinHeap::new();

    for (byte, &frequency) in frequencies.iter().enumerate() {
        if frequency > 0 {
            heap.push(Node::Leaf {
                byte: byte as u8,
                weight: frequency,
            });
        }
    }

    Ok(heap)
}

pub fn build_huffman_tree(mut heap: MinHeap<Node>) -> Option<Node> {
    while heap.len() > 1 {
        let left = heap.pop().unwrap();
        let right = heap.pop().unwrap();

        let weight = left.weight() + right.weight();

        let parent = Node::Internal {
            weight: weight,
            left: Box::new(left),
            right: Box::new(right),
        };

        heap.push(parent);
    }

    heap.pop()
}

pub fn build_hashmap_characters_code_from_huffman_tree(root: &Node) -> HashMap<u8, Code> {
    let mut hash: HashMap<u8, Code> = HashMap::new();
    let bits: u64 = 0;
    let len: u8 = 0;

    walk(&root, bits, len, &mut hash);
    hash
}

fn walk(n: &Node, bits: u64, len: u8, hash: &mut HashMap<u8, Code>) {
    match n {
        Node::Leaf { byte, .. } => {
            let c = if len == 0 {
                Code { bits: 1, len: 0 }
            } else {
                Code {
                    bits: bits,
                    len: len,
                }
            };
            hash.insert(*byte, c);
        }
        Node::Internal { left, right, .. } => {
            walk(left, (bits << 1) | 0, len + 1, hash);
            walk(right, (bits << 1) | 1, len + 1, hash);
        }
    }
}

fn serialize_huffman_tree<W: io::Write>(node: &Node, writer: &mut BitWriter<W>) -> io::Result<()> {
    match node {
        Node::Leaf { byte, .. } => {
            writer.write_bit(true)?;
            writer.write_byte(*byte)?;
        }

        Node::Internal { left, right, .. } => {
            let _ = writer.write_bit(false);

            let _ = serialize_huffman_tree(left, writer);
            let _ = serialize_huffman_tree(right, writer);
        }
    }

    Ok(())
}

pub fn compress(input_path: &str, output_path: &str) -> io::Result<()> {
    let frequencies = count_frequencies(input_path)?;
    let tree = build_huffman_tree(frequencies).unwrap();
    let codes = build_hashmap_characters_code_from_huffman_tree(&tree);

    let input = File::open(input_path)?;
    let mut reader = BufReader::new(input);

    let output = File::create(output_path)?;
    let output = BufWriter::new(output);

    let mut writer = BitWriter::new(output);
    let mut buffer = [0u8; 8192];

    serialize_huffman_tree(&tree, &mut writer)?;

    loop {
        let n = reader.read(&mut buffer)?;

        if n == 0 {
            break;
        }

        for &byte in &buffer[..n] {
            let code = &codes[&byte];

            for i in (0..code.len).rev() {
                let bit = ((code.bits >> i) & 1) != 0;
                writer.write_bit(bit)?;
            }
        }
    }

    writer.finish()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_frequencies() {
        let path = "teste.txt";

        let mut heap = count_frequencies(path).unwrap();

        assert_eq!(heap.pop().unwrap().weight(), 1);
        assert_eq!(heap.pop().unwrap().weight(), 2);
        assert_eq!(heap.pop().unwrap().weight(), 3);
    }

    #[test]
    fn test_build_huffman_tree() {
        let mut heap: MinHeap<Node> = MinHeap::new();
        heap.push(Node::Leaf {
            byte: b'a',
            weight: 3,
        });
        heap.push(Node::Leaf {
            byte: b'b',
            weight: 2,
        });
        heap.push(Node::Leaf {
            byte: b'c',
            weight: 1,
        });

        let root = build_huffman_tree(heap).unwrap();

        assert_eq!(root.weight(), 6);

        let mut stack: Vec<&Node> = Vec::new();
        let mut current_node: Option<&Node> = Some(&root);

        while let Some(node) = current_node {
            match node {
                Node::Leaf { .. } => {}
                Node::Internal {
                    weight,
                    left,
                    right,
                } => {
                    assert_eq!(*weight, left.weight() + right.weight());
                    stack.push(right.as_ref());
                    stack.push(left.as_ref());
                }
            }

            current_node = stack.pop();
        }
    }

    #[test]
    fn test_letter_to_code() {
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

        let codes = build_hashmap_characters_code_from_huffman_tree(&root);

        assert_eq!(codes[&b'a'].bits, 0);
        assert_eq!(codes[&b'a'].len, 1);
        assert_eq!(codes[&b'c'].bits, 2);
        assert_eq!(codes[&b'c'].len, 2);
        assert_eq!(codes[&b'b'].bits, 3);
        assert_eq!(codes[&b'b'].len, 2);
    }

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

        serialize_huffman_tree(&root, &mut bit_writer);
        let bytes_vec = bit_writer.finish().unwrap();

        // 29 bits
        assert_eq!(bytes_vec.len(), 4);
        assert_eq!(bytes_vec.last().unwrap() << 5, 0);
    }
}
