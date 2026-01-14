use clap::Parser;
use std::cmp::Ordering;
use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

type MyResult<T> = Result<T, Box<dyn Error>>;

#[derive(Parser, Debug)]
#[command(author, version, about = "Rust version of comm")]
struct Args {
    /// First file
    file1: String,

    /// Second file
    file2: String,

    /// Suppress column 1 (lines unique to file1)
    #[arg(short = '1')]
    suppress_col1: bool,

    /// Suppress column 2 (lines unique to file2)
    #[arg(short = '2')]
    suppress_col2: bool,

    /// Suppress column 3 (common lines)
    #[arg(short = '3')]
    suppress_col3: bool,

    /// Case insensitive comparison
    #[arg(short = 'i')]
    insensitive: bool,
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}

fn run(args: Args) -> MyResult<()> {
    let file1 = open(&args.file1)?;
    let file2 = open(&args.file2)?;

    let mut lines1 = file1.lines().peekable();
    let mut lines2 = file2.lines().peekable();

    loop {
        match (lines1.peek(), lines2.peek()) {
            (None, None) => break,
            (Some(_), None) => {
                if let Some(Ok(line)) = lines1.next() {
                    if !args.suppress_col1 {
                        println!("{}", line);
                    }
                }
            }
            (None, Some(_)) => {
                if let Some(Ok(line)) = lines2.next() {
                    if !args.suppress_col2 {
                        let prefix = if args.suppress_col1 { "" } else { "\t" };
                        println!("{}{}", prefix, line);
                    }
                }
            }
            (Some(Ok(line1)), Some(Ok(line2))) => {
                let cmp_line1 = if args.insensitive { line1.to_lowercase() } else { line1.clone() };
                let cmp_line2 = if args.insensitive { line2.to_lowercase() } else { line2.clone() };

                match cmp_line1.cmp(&cmp_line2) {
                    Ordering::Less => {
                        if !args.suppress_col1 {
                            println!("{}", line1);
                        }
                        lines1.next();
                    }
                    Ordering::Greater => {
                        if !args.suppress_col2 {
                            let prefix = if args.suppress_col1 { "" } else { "\t" };
                            println!("{}{}", prefix, line2);
                        }
                        lines2.next();
                    }
                    Ordering::Equal => {
                        if !args.suppress_col3 {
                            let prefix = match (args.suppress_col1, args.suppress_col2) {
                                (true, true) => "",
                                (true, false) | (false, true) => "\t",
                                (false, false) => "\t\t",
                            };
                            println!("{}{}", prefix, line1);
                        }
                        lines1.next();
                        lines2.next();
                    }
                }
            }
            _ => break,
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
