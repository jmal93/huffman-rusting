use std::{
    collections::HashMap,
    env,
    fs::{exists, read_to_string},
    ops::Index,
    process::exit,
};

use min_heap::MinHeap;

#[derive(PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Node {
    weight: usize,
    letter: char,
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = parse_args(&args);
    let content = get_file_contents(file_path);
    let heap = build_node_min_heap(content);

    dbg!(heap);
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
        heap.push(Node { letter, weight });
    }

    heap
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_min_heap() {
        let content: String = "abracadabra".to_owned();

        let mut heap: MinHeap<Node> = build_node_min_heap(content);

        assert_eq!(heap.pop().unwrap().letter, 'c');
        assert_eq!(heap.pop().unwrap().letter, 'd');
        assert_eq!(heap.pop().unwrap().letter, 'b');
        assert_eq!(heap.pop().unwrap().letter, 'r');
        assert_eq!(heap.pop().unwrap().letter, 'a');
    }
}
