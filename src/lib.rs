use std::{
    collections::HashMap,
    fs::{exists, read_to_string},
    process::exit,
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

pub fn build_node_min_heap(content: String) -> MinHeap<Node> {
    let mut heap: MinHeap<Node> = MinHeap::new();
    let mut frequencies: HashMap<char, usize> = HashMap::new();

    for c in content.chars() {
        *frequencies.entry(c).or_insert(0) += 1;
    }

    for (letter, weight) in frequencies {
        heap.push(Node::Leaf { letter, weight });
    }

    heap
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

pub fn build_hashmap_characters_code(root: Node) -> HashMap<char, Code> {
    let mut hash: HashMap<char, Code> = HashMap::new();
    let bits: u64 = 0;
    let len: u8 = 0;

    walk(&root, bits, len, &mut hash);
    hash
}

fn walk(n: &Node, bits: u64, len: u8, hash: &mut HashMap<char, Code>) {
    match n {
        Node::Leaf { letter, .. } => {
            let c = if len == 0 {
                Code { bits: 1, len: 0 }
            } else {
                Code {
                    bits: bits,
                    len: len,
                }
            };
            hash.insert(*letter, c);
        }
        Node::Internal { left, right, .. } => {
            walk(left, (bits << 1) | 0, len + 1, hash);
            walk(right, (bits << 1) | 1, len + 1, hash);
        }
    }
}

fn serialize_huffman_tree(node: &Node, writer: &mut BitWriter) {
    match node {
        Node::Leaf { letter, .. } => {
            writer.write_bit(true);

            let mut buf = [0u8; 4];
            let encoded = letter.encode_utf8(&mut buf);

            let len = encoded.len() - 1;
            writer.write_bit((len & 0b10) != 0);
            writer.write_bit((len & 0b01) != 0);

            for &byte in encoded.as_bytes() {
                writer.write_byte(byte);
            }
        }

        Node::Internal { left, right, .. } => {
            writer.write_bit(false);

            serialize_huffman_tree(left, writer);
            serialize_huffman_tree(right, writer);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_min_heap() {
        let content: String = "abracadabra".to_owned();

        let mut heap: MinHeap<Node> = build_node_min_heap(content);

        assert!(matches!(heap.pop(), Some(Node::Leaf { weight: 1, .. })));
        assert!(matches!(heap.pop(), Some(Node::Leaf { weight: 1, .. })));
        assert!(matches!(heap.pop(), Some(Node::Leaf { weight: 2, .. })));
        assert!(matches!(heap.pop(), Some(Node::Leaf { weight: 2, .. })));
        assert!(matches!(heap.pop(), Some(Node::Leaf { weight: 5, .. })));
    }

    #[test]
    fn test_build_huffman_tree() {
        let mut heap: MinHeap<Node> = MinHeap::new();
        heap.push(Node::Leaf {
            letter: 'a',
            weight: 3,
        });
        heap.push(Node::Leaf {
            letter: 'b',
            weight: 2,
        });
        heap.push(Node::Leaf {
            letter: 'c',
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
            letter: 'a',
            weight: 3,
        };
        let node_b = Node::Leaf {
            letter: 'b',
            weight: 2,
        };
        let node_c = Node::Leaf {
            letter: 'c',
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

        let codes = build_hashmap_characters_code(root);

        assert_eq!(codes[&'a'].bits, 0);
        assert_eq!(codes[&'a'].len, 1);
        assert_eq!(codes[&'c'].bits, 2);
        assert_eq!(codes[&'c'].len, 2);
        assert_eq!(codes[&'b'].bits, 3);
        assert_eq!(codes[&'b'].len, 2);
    }

    #[test]
    fn test_serialize_huffman_tree() {
        let node_a = Node::Leaf {
            letter: 'a',
            weight: 3,
        };
        let node_b = Node::Leaf {
            letter: 'b',
            weight: 2,
        };
        let node_c = Node::Leaf {
            letter: 'c',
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
        let mut bit_writer = BitWriter::new();

        serialize_huffman_tree(&root, &mut bit_writer);
        let bytes_vec = bit_writer.into_bytes();

        // 35 bits
        assert_eq!(bytes_vec.len(), 5);
        assert_eq!(bytes_vec.last().unwrap() << 3, 0);
    }
}
