use std::env;

use huffman::*;

fn main() {
    let args: Vec<String> = env::args().collect();
    let _ = compress(&args[0], &args[1]);
}
