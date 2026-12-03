use std::env;
use std::process;

use huffman::{Config, Process, compress};

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        println!("Problem parsing arguments: {err}");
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
