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
    pub fn build(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        args.next();
        let option_process = match args.next() {
            Some(arg) => match arg.as_str() {
                "-c" => Process::Compress,
                "-d" => Process::Decompress,
                _ => return Err("Invalid option. Use -c or -d"),
            },
            None => return Err("Invalid command usage"),
        };

        let input_path = match args.next() {
            Some(arg) => PathBuf::from(arg),
            None => return Err("Invalid input path"),
        };

        let output_path = match args.next() {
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

#[cfg(test)]
mod build {
    use super::*;

    fn build(args: &[&str]) -> Result<Config, &'static str> {
        Config::build(args.iter().map(|s| s.to_string()))
    }

    #[test]
    fn success_default_output() {
        let config = build(&["huffman", "-c", "input.txt"]).unwrap();

        assert!(matches!(config.get_process(), Process::Compress));
        assert_eq!(config.get_input_path(), &PathBuf::from("input.txt"));
        assert_eq!(config.get_output_path(), &PathBuf::from("input.huff"));
    }

    #[test]
    fn success_custom_output() {
        let config = build(&["huffman", "-c", "input.txt", "result"]).unwrap();

        assert!(matches!(config.get_process(), Process::Compress));
        assert_eq!(config.get_input_path(), &PathBuf::from("input.txt"));
        assert_eq!(config.get_output_path(), &PathBuf::from("result.huff"));
    }

    #[test]
    fn failure_invalid_options() {
        let result = build(&["huffman", "-f", "input.txt", "result"]);

        assert!(matches!(result, Err("Invalid option. Use -c or -d")));
    }
}
