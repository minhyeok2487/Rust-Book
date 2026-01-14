use clap::Parser;
use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

type MyResult<T> = Result<T, Box<dyn Error>>;

#[derive(Parser, Debug)]
#[command(author, version, about = "Rust version of cat")]
struct Args {
    /// Input file(s)
    #[arg(default_value = "-")]
    files: Vec<String>,

    /// Number all output lines
    #[arg(short = 'n', long = "number", conflicts_with = "number_nonblank")]
    number_lines: bool,

    /// Number non-blank output lines
    #[arg(short = 'b', long = "number-nonblank")]
    number_nonblank: bool,
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}

fn run(args: Args) -> MyResult<()> {
    for filename in &args.files {
        match open(filename) {
            Err(e) => eprintln!("Failed to open {}: {}", filename, e),
            Ok(reader) => {
                let mut line_num = 0;
                for line_result in reader.lines() {
                    let line = line_result?;
                    if args.number_lines {
                        line_num += 1;
                        println!("{:6}\t{}", line_num, line);
                    } else if args.number_nonblank {
                        if line.is_empty() {
                            println!();
                        } else {
                            line_num += 1;
                            println!("{:6}\t{}", line_num, line);
                        }
                    } else {
                        println!("{}", line);
                    }
                }
            }
        }
    }
    Ok(())
}

fn open(filename: &str) -> MyResult<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?))),
    }
}
