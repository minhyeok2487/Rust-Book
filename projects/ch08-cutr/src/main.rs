use clap::{ArgGroup, Parser};
use csv::{ReaderBuilder, StringRecord, WriterBuilder};
use regex::Regex;
use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::ops::Range;

type MyResult<T> = Result<T, Box<dyn Error>>;

#[derive(Debug, Clone)]
enum Extract {
    Bytes(Vec<Range<usize>>),
    Chars(Vec<Range<usize>>),
    Fields(Vec<Range<usize>>),
}

#[derive(Parser, Debug)]
#[command(author, version, about = "Rust version of cut")]
#[command(group(ArgGroup::new("extract").required(true).args(["bytes", "chars", "fields"])))]
struct Args {
    /// Input file(s)
    #[arg(default_value = "-")]
    files: Vec<String>,

    /// Select bytes
    #[arg(short = 'b', long, value_name = "LIST", conflicts_with_all = ["chars", "fields"])]
    bytes: Option<String>,

    /// Select characters
    #[arg(short = 'c', long, value_name = "LIST", conflicts_with_all = ["bytes", "fields"])]
    chars: Option<String>,

    /// Select fields
    #[arg(short = 'f', long, value_name = "LIST", conflicts_with_all = ["bytes", "chars"])]
    fields: Option<String>,

    /// Field delimiter
    #[arg(short = 'd', long, value_name = "DELIM", default_value = "\t")]
    delimiter: String,
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}

fn run(args: Args) -> MyResult<()> {
    let extract = if let Some(ref bytes) = args.bytes {
        Extract::Bytes(parse_range(bytes)?)
    } else if let Some(ref chars) = args.chars {
        Extract::Chars(parse_range(chars)?)
    } else if let Some(ref fields) = args.fields {
        Extract::Fields(parse_range(fields)?)
    } else {
        unreachable!("One of bytes, chars, or fields must be specified");
    };

    let delimiter = if args.delimiter.len() != 1 {
        return Err(format!("Delimiter must be a single character: '{}'", args.delimiter).into());
    } else {
        args.delimiter.chars().next().unwrap() as u8
    };

    for filename in &args.files {
        match open(filename) {
            Err(e) => eprintln!("{}: {}", filename, e),
            Ok(reader) => {
                process_file(reader, &extract, delimiter)?;
            }
        }
    }

    Ok(())
}

fn process_file(
    reader: Box<dyn BufRead>,
    extract: &Extract,
    delimiter: u8,
) -> MyResult<()> {
    match extract {
        Extract::Bytes(ranges) => {
            for line in reader.lines() {
                let line = line?;
                println!("{}", extract_bytes(&line, ranges));
            }
        }
        Extract::Chars(ranges) => {
            for line in reader.lines() {
                let line = line?;
                println!("{}", extract_chars(&line, ranges));
            }
        }
        Extract::Fields(ranges) => {
            let mut csv_reader = ReaderBuilder::new()
                .has_headers(false)
                .delimiter(delimiter)
                .from_reader(reader);

            let mut writer = WriterBuilder::new()
                .delimiter(delimiter)
                .from_writer(io::stdout());

            for result in csv_reader.records() {
                let record = result?;
                let fields = extract_fields(&record, ranges);
                writer.write_record(&fields)?;
            }
            writer.flush()?;
        }
    }
    Ok(())
}

fn parse_range(range: &str) -> MyResult<Vec<Range<usize>>> {
    let range_re = Regex::new(r"^(\d+)-(\d+)$").unwrap();
    let single_re = Regex::new(r"^(\d+)$").unwrap();
    let start_re = Regex::new(r"^(\d+)-$").unwrap();
    let end_re = Regex::new(r"^-(\d+)$").unwrap();

    range
        .split(',')
        .map(|part| {
            let part = part.trim();
            if let Some(caps) = range_re.captures(part) {
                let start: usize = caps[1].parse()?;
                let end: usize = caps[2].parse()?;
                if start > end {
                    return Err(format!("Invalid range: {}-{}", start, end).into());
                }
                if start == 0 || end == 0 {
                    return Err("Positions start from 1, not 0".into());
                }
                Ok(start - 1..end)
            } else if let Some(caps) = single_re.captures(part) {
                let n: usize = caps[1].parse()?;
                if n == 0 {
                    return Err("Positions start from 1, not 0".into());
                }
                Ok(n - 1..n)
            } else if let Some(caps) = start_re.captures(part) {
                let start: usize = caps[1].parse()?;
                if start == 0 {
                    return Err("Positions start from 1, not 0".into());
                }
                Ok(start - 1..usize::MAX)
            } else if let Some(caps) = end_re.captures(part) {
                let end: usize = caps[1].parse()?;
                if end == 0 {
                    return Err("Positions start from 1, not 0".into());
                }
                Ok(0..end)
            } else {
                Err(format!("Invalid range: {}", part).into())
            }
        })
        .collect()
}

fn extract_bytes(line: &str, ranges: &[Range<usize>]) -> String {
    let bytes = line.as_bytes();
    let mut result = Vec::new();

    for range in ranges {
        let start = range.start;
        let end = range.end.min(bytes.len());
        if start < bytes.len() {
            result.extend_from_slice(&bytes[start..end]);
        }
    }

    String::from_utf8_lossy(&result).to_string()
}

fn extract_chars(line: &str, ranges: &[Range<usize>]) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut result = String::new();

    for range in ranges {
        let start = range.start;
        let end = range.end.min(chars.len());
        if start < chars.len() {
            result.extend(&chars[start..end]);
        }
    }

    result
}

fn extract_fields(record: &StringRecord, ranges: &[Range<usize>]) -> Vec<String> {
    let mut result = Vec::new();

    for range in ranges {
        let start = range.start;
        let end = range.end.min(record.len());
        if start < record.len() {
            for i in start..end {
                if let Some(field) = record.get(i) {
                    result.push(field.to_string());
                }
            }
        }
    }

    result
}

fn open(filename: &str) -> MyResult<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?))),
    }
}
