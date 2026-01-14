use clap::Parser;
use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom};

type MyResult<T> = Result<T, Box<dyn Error>>;

#[derive(Parser, Debug)]
#[command(author, version, about = "Rust version of tail")]
struct Args {
    /// Input file(s)
    #[arg(default_value = "-")]
    files: Vec<String>,

    /// Number of lines
    #[arg(short = 'n', long, default_value = "10", conflicts_with = "bytes")]
    lines: String,

    /// Number of bytes
    #[arg(short = 'c', long)]
    bytes: Option<String>,
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}

fn run(args: Args) -> MyResult<()> {
    for filename in &args.files {
        if filename == "-" {
            let reader = BufReader::new(io::stdin());
            let num_lines: usize = args.lines.parse().unwrap_or(10);
            print_last_lines_stdin(reader, num_lines)?;
        } else {
            match File::open(filename) {
                Err(e) => eprintln!("{}: {}", filename, e),
                Ok(file) => {
                    if let Some(ref bytes_str) = args.bytes {
                        let num_bytes: i64 = bytes_str.parse()?;
                        print_last_bytes(&file, num_bytes)?;
                    } else {
                        let num_lines: usize = args.lines.parse()?;
                        print_last_lines(&file, num_lines)?;
                    }
                }
            }
        }
    }
    Ok(())
}

fn print_last_lines_stdin(reader: impl BufRead, num: usize) -> MyResult<()> {
    let lines: Vec<String> = reader.lines().filter_map(|l| l.ok()).collect();
    let start = lines.len().saturating_sub(num);
    for line in &lines[start..] {
        println!("{}", line);
    }
    Ok(())
}

fn print_last_lines(file: &File, num: usize) -> MyResult<()> {
    let reader = BufReader::new(file);
    let lines: Vec<String> = reader.lines().filter_map(|l| l.ok()).collect();
    let start = lines.len().saturating_sub(num);
    for line in &lines[start..] {
        println!("{}", line);
    }
    Ok(())
}

fn print_last_bytes(file: &File, num: i64) -> MyResult<()> {
    let mut file = file.try_clone()?;
    let file_len = file.metadata()?.len() as i64;
    let start = (file_len - num).max(0) as u64;
    file.seek(SeekFrom::Start(start))?;
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer)?;
    print!("{}", String::from_utf8_lossy(&buffer));
    Ok(())
}
