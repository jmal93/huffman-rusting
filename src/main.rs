use std::env;
use std::path::PathBuf;
use std::process;

use huffman::compress;

enum Process {
    Compress,
    Decompress,
}

struct Config {
    process: Process,
    input_path: PathBuf,
    output_path: PathBuf,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 || args.len() > 4 {
            return Err("Usage: huffman <-c|-d> <input> [output_path]");
        }

        let option_process = match args[1].as_str() {
            "-c" => Process::Compress,
            "-d" => Process::Decompress,
            _ => return Err("Invalid option. Use -c or -d"),
        };

        let input_path = PathBuf::from(&args[2]);

        let output_path = match args.get(3) {
            Some(path) => PathBuf::from(path).with_extension("huff"),
            None => input_path.with_extension("huff"),
        };

        Ok(Self {
            process: option_process,
            input_path: input_path,
            output_path: output_path,
        })
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        println!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    let result = match config.process {
        Process::Compress => compress(&config.input_path, &config.output_path),
        _ => {
            unimplemented!()
        }
    };

    if let Err(err) = result {
        eprintln!("Error processing file: {err}");
        process::exit(1);
    }
}
