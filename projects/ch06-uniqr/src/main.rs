use clap::Parser;
use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};

type MyResult<T> = Result<T, Box<dyn Error>>;

#[derive(Parser, Debug)]
#[command(author, version, about = "Rust version of uniq")]
struct Args {
    /// Input file
    #[arg(default_value = "-")]
    in_file: String,

    /// Output file
    out_file: Option<String>,

    /// Show counts
    #[arg(short = 'c', long)]
    count: bool,
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}

fn run(args: Args) -> MyResult<()> {
    let mut reader = open(&args.in_file)
        .map_err(|e| format!("{}: {}", args.in_file, e))?;

    let mut writer = create_output(&args.out_file)?;

    let mut prev_line = String::new();
    let mut count: u64 = 0;

    let mut print_line = |count: u64, line: &str| -> MyResult<()> {
        if count > 0 {
            if args.count {
                write!(writer, "{:4} {}", count, line)?;
            } else {
                write!(writer, "{}", line)?;
            }
        }
        Ok(())
    };

    let mut line = String::new();
    loop {
        let bytes = reader.read_line(&mut line)?;
        if bytes == 0 {
            break;
        }

        if line.trim_end() != prev_line.trim_end() {
            print_line(count, &prev_line)?;
            prev_line = line.clone();
            count = 0;
        }
        count += 1;
        line.clear();
    }

    print_line(count, &prev_line)?;

    Ok(())
}

fn open(filename: &str) -> MyResult<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?))),
    }
}

fn create_output(filename: &Option<String>) -> MyResult<Box<dyn Write>> {
    match filename {
        Some(name) => Ok(Box::new(File::create(name)?)),
        None => Ok(Box::new(io::stdout())),
    }
}
