use clap::Parser;
use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

type MyResult<T> = Result<T, Box<dyn Error>>;

#[derive(Parser, Debug)]
#[command(author, version, about = "Rust version of wc")]
struct Args {
    /// Input file(s)
    #[arg(default_value = "-")]
    files: Vec<String>,

    /// Show line count
    #[arg(short = 'l', long)]
    lines: bool,

    /// Show word count
    #[arg(short = 'w', long)]
    words: bool,

    /// Show byte count
    #[arg(short = 'c', long, conflicts_with = "chars")]
    bytes: bool,

    /// Show character count
    #[arg(short = 'm', long)]
    chars: bool,
}

#[derive(Debug, Default)]
struct FileInfo {
    lines: usize,
    words: usize,
    bytes: usize,
    chars: usize,
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}

fn run(mut args: Args) -> MyResult<()> {
    // 옵션이 하나도 없으면 모두 출력
    if !args.lines && !args.words && !args.bytes && !args.chars {
        args.lines = true;
        args.words = true;
        args.bytes = true;
    }

    let mut total = FileInfo::default();
    let num_files = args.files.len();

    for filename in &args.files {
        match open(filename) {
            Err(e) => eprintln!("{}: {}", filename, e),
            Ok(reader) => {
                let info = count(reader)?;
                print_info(&args, &info, filename);
                total.lines += info.lines;
                total.words += info.words;
                total.bytes += info.bytes;
                total.chars += info.chars;
            }
        }
    }

    if num_files > 1 {
        print_info(&args, &total, "total");
    }

    Ok(())
}

fn print_info(args: &Args, info: &FileInfo, filename: &str) {
    if args.lines {
        print!("{:8}", info.lines);
    }
    if args.words {
        print!("{:8}", info.words);
    }
    if args.bytes {
        print!("{:8}", info.bytes);
    }
    if args.chars {
        print!("{:8}", info.chars);
    }
    if filename != "-" {
        print!(" {}", filename);
    }
    println!();
}

fn count(mut reader: impl BufRead) -> MyResult<FileInfo> {
    let mut info = FileInfo::default();
    let mut line = String::new();

    loop {
        let bytes = reader.read_line(&mut line)?;
        if bytes == 0 {
            break;
        }
        info.lines += 1;
        info.bytes += bytes;
        info.words += line.split_whitespace().count();
        info.chars += line.chars().count();
        line.clear();
    }

    Ok(info)
}

fn open(filename: &str) -> MyResult<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?))),
    }
}
