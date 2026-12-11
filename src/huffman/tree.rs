use min_heap::MinHeap;
use std::io::{Read, Result};

#[derive(Debug)]
pub enum Node {
    Leaf {
        byte: u8,
        weight: u64,
    },
    Internal {
        weight: u64,
        left: Box<Node>,
        right: Box<Node>,
    },
}

impl Node {
    pub fn weight(&self) -> u64 {
        match self {
            Node::Leaf { weight, .. } => *weight,
            Node::Internal { weight, .. } => *weight,
        }
    }
}

impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        self.weight() == other.weight()
    }
}

impl Eq for Node {}

impl Ord for Node {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.weight().cmp(&other.weight())
    }
}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

pub fn build_huffman_tree(reader: &mut impl Read) -> Option<Node> {
    let frequencies = count_frequencies(reader).ok()?;
    min_heap_node_to_huffman_tree(frequencies)
}
 
fn count_frequencies(reader: &mut impl Read) -> Result<MinHeap<Node>> {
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

fn min_heap_node_to_huffman_tree(mut heap: MinHeap<Node>) -> Option<Node> {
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

#[cfg(test)]
mod huffman {
    use super::*;

    #[test]
    fn test_count_frequencies() {
        struct TestReader {
            buffer: Vec<u8>,
        }

        impl TestReader {
            fn new(v: Vec<u8>) -> Self {
                TestReader { buffer: v }
            }
        }

        impl Read for TestReader {
            fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
                let item = self.buffer.pop();
                match item {
                    Some(result) => {
                        buf[0] = result;
                        Ok(1 as usize)
                    }
                    None => Ok(0 as usize),
                }
            }
        }

        let mut test_reader = TestReader::new(vec![b'a', b'a', b'a', b'b', b'b', b'c']);

        let mut heap = count_frequencies(&mut test_reader).unwrap();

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

        let root = min_heap_node_to_huffman_tree(heap).unwrap();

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
}
