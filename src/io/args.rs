use std::path::PathBuf;

pub enum Process {
    Compress,
    Decompress,
}

pub struct Config {
    process: Process,
    input_path: PathBuf,
    output_path: PathBuf,
}

impl Config {
    pub fn build(args: &[String]) -> Result<Config, &'static str> {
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

    pub fn get_process(&self) -> &Process {
        &self.process
    }

    pub fn get_input_path(&self) -> &PathBuf {
        &self.input_path
    }

    pub fn get_output_path(&self) -> &PathBuf {
        &self.output_path
    }
}
