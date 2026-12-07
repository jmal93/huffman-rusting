use std::env;
use std::process;

use huffman::{Config, Process, compress};

fn main() {
    let config = Config::build(env::args()).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    let result = match config.get_process() {
        Process::Compress => compress(config.get_input_path(), config.get_output_path()),
        _ => {
            unimplemented!()
        }
    };

    if let Err(err) = result {
        eprintln!("Error processing file: {err}");
        process::exit(1);
    }
}
