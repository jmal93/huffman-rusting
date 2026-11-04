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
    letter: char,
    weight: usize,
}

fn main() {
    let mut heap: MinHeap<Node> = MinHeap::new();
    let mut frequencies: HashMap<char, usize> = HashMap::new();

    let args: Vec<String> = env::args().collect();
    let file_path = parse_args(&args);
    let content = get_file_contents(file_path);

    for c in content.chars() {
        *frequencies.entry(c).or_insert(0) += 1;
    }

    for (letter, weight) in frequencies {
        heap.push(Node { letter, weight });
    }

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
