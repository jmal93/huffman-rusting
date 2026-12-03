use std::env;
use std::process;

use huffman::compress;

enum Process {
    Compress,
    Decompress,
}

struct Config {
    process: Process,
    input_path: String,
    output_path: String,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        let option_process = match args[1].as_str() {
            "-c" => Process::Compress,
            "-d" => Process::Decompress,
            _ => return Err("Invalid option. Use -c or -d"),
        };

        Ok(Self {
            process: option_process,
            input_path: args[2].clone(),
            output_path: args[3].clone(),
        })
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        print!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    let result = match config.process {
        Process::Compress => {compress(&config.input_path, &config.output_path)}
        _ => {unimplemented!()}
    };

    if let Err(err) = result {
        eprintln!("Error processing file: {err}");
        process::exit(1);
    }
}
