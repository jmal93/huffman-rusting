use crate::huffman::tree::Node;
use std::collections::HashMap;

pub struct Code {
    bits: u64,
    len: u8,
}

impl Code {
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
