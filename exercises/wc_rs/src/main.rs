use gumdrop::Options;
use anyhow::Result;

// replace with octox ulib later!!!
use std::io::{self, BufRead, BufReader};
use std::fs::File;

/// Rust version of `wc`
#[derive(Debug, Options)]
struct Args {
    /// Print this help message
    #[options(help_flag)]
    help: bool,

    /// Show line count
    #[options(short = "l")]
    lines: bool,

    /// Show word count
    #[options(short = "w")]
    words: bool,

    /// Show byte count
    #[options(short = "c")]
    bytes: bool,

    /// Show character count
    #[options(short = "m")]
    chars: bool,

    /// Input file(s)
    #[options(free)]
    files: Vec<String>,
}

#[derive(Debug, PartialEq)]
struct FileInfo {
    num_lines: usize,
    num_words: usize,
    num_bytes: usize,
    num_chars: usize,
}

fn main() {
    if let Err(e) = run(Args::parse_args_default_or_exit()) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn open(filename: &str) -> Result<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?))),
    }
}

fn run(mut args: Args) -> Result<()> {
    if [args.words, args.bytes, args.chars, args.lines]
        .iter()
        .all(|v| v == &false)
    {
        args.lines = true;
        args.words = true;
        args.bytes = true;
    }

    for filename in &args.files {
        match open(filename) {
            Err(err) => eprintln!("{filename}: {err}"),
            Ok(file) => {
                let info = count(file)?;
                println!("{:?}", info);
            },
        }
    }

    Ok(())
}

fn count(mut file: impl BufRead) -> Result<FileInfo> {
    let mut num_lines = 0;
    let mut num_words = 0;
    let mut num_bytes = 0;
    let mut num_chars = 0;

    let mut line = String::new();

    loop {
        let line_bytes = file.read_line(&mut line)?;
        if line_bytes == 0 {
            break;
        }
        num_bytes += line_bytes;
        num_lines += 1;
        num_words += line.split_whitespace().count();
        num_chars += line.chars().count();
        line.clear();
    }

    let mut line = String::new();
       Ok(FileInfo {
        num_lines,
        num_words,
        num_bytes,
        num_chars,
    })
}

#[cfg(test)] mod tests {
    use super::{count, FileInfo};
    use std::io::Cursor;

    #[test]
    fn test_count() {
        let text = "I don't want the world.\nI just want your half.\r\n";
        let info = count(Cursor::new(text)); assert!(info.is_ok());

        let expected = FileInfo {
            num_lines: 2,
            num_words: 10,
            num_chars: 48,
            num_bytes: 48,
        };

        assert_eq!(info.unwrap(), expected);
    }
}
