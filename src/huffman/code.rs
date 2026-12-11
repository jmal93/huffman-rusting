use crate::huffman::tree::Node;
use std::collections::HashMap;

#[derive(Hash, PartialEq, Eq, Clone, Copy, Debug)]
pub struct Code {
    bits: u64,
    len: u8,
}

impl Code {
    pub fn new(bits: u64, len: u8) -> Self {
        Self { bits, len }
    }

    pub fn get_len(&self) -> u8 {
        self.len
    }

    pub fn get_bits(&self) -> u64 {
        self.bits
    }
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

pub fn build_hashmap_code_characters_from_huffman_tree(root: &Node) -> HashMap<Code, u8> {
    let mut hash: HashMap<Code, u8> = HashMap::new();
    walk_reverse(root, 0, 0, &mut hash);
    hash
}

fn walk_reverse(n: &Node, bits: u64, len: u8, hash: &mut HashMap<Code, u8>) {
    match n {
        Node::Leaf { byte, .. } => {
            let code = if len == 0 {
                Code { bits: 1, len: 0 }
            } else {
                Code { bits, len }
            };
            hash.insert(code, *byte);
        }
        Node::Internal { left, right, .. } => {
            walk_reverse(left, bits << 1, len + 1, hash);
            walk_reverse(right, (bits << 1) | 1, len + 1, hash);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> Node {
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

        root
    }

    #[test]
    fn test_letter_to_code() {
        let root = setup();

        let codes = build_hashmap_characters_code_from_huffman_tree(&root);

        assert_eq!(codes[&b'a'].bits, 0);
        assert_eq!(codes[&b'a'].len, 1);
        assert_eq!(codes[&b'c'].bits, 2);
        assert_eq!(codes[&b'c'].len, 2);
        assert_eq!(codes[&b'b'].bits, 3);
        assert_eq!(codes[&b'b'].len, 2);
    }

    #[test]
    fn test_code_to_letter() {
        let root = setup();

        let codes = build_hashmap_code_characters_from_huffman_tree(&root);

        let code_a = Code { bits: 0, len: 1 };
        let code_b = Code { bits: 3, len: 2 };
        let code_c = Code { bits: 2, len: 2 };

        assert_eq!(codes[&code_a], b'a');
        assert_eq!(codes[&code_b], b'b');
        assert_eq!(codes[&code_c], b'c');
    }
}
