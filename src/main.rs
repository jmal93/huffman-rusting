use std::env;

use huffman::*;

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = parse_args(&args);
    let content = get_file_contents(file_path);
    let heap = build_node_min_heap(content);
    let tree = build_huffman_tree(heap);
    dbg!(tree);
}
