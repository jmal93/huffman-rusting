use std::{
    collections::HashMap,
    env,
    fs::{exists, read_to_string},
    process::exit,
};

use min_heap::MinHeap;

#[derive(Debug)]
enum Node {
    Leaf {
        letter: char,
        weight: usize,
    },
    Internal {
        weight: usize,
        left: Box<Node>,
        right: Box<Node>,
    },
}

impl Node {
    fn weight(&self) -> usize {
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

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = parse_args(&args);
    let content = get_file_contents(file_path);
    let heap = build_node_min_heap(content);
    let tree = build_huffman_tree(heap);
}

fn parse_args(args: &Vec<String>) -> &str {
    if args.len() < 2 {
        println!("Input the filepath");
        exit(2);
    }

    &args[1]
}

fn get_file_contents(path: &str) -> String {
    if !exists(path).unwrap() {
        println!("File does not exists");
        exit(2);
    }

    read_to_string(path).unwrap()
}

fn build_node_min_heap(content: String) -> MinHeap<Node> {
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

fn build_huffman_tree(mut heap: MinHeap<Node>) -> Option<Node> {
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
}
