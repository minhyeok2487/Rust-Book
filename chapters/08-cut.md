# Chapter 8: 촌철살인 - cut

---

`cut`은 텍스트의 각 줄에서 특정 부분을 잘라내는 유틸리티입니다. 바이트, 문자, 또는 필드 단위로 데이터를 추출할 수 있으며, CSV 파일 처리에 매우 유용합니다.

## 8.1 cut의 작동 방식

### 기본 사용법

```bash
# 바이트 위치로 추출
$ echo "Hello World" | cut -b 1-5
Hello

# 문자 위치로 추출
$ echo "Hello World" | cut -c 7-11
World

# 필드로 추출 (탭 구분자)
$ echo -e "a\tb\tc" | cut -f 2
b

# 필드로 추출 (쉼표 구분자)
$ echo "a,b,c" | cut -d ',' -f 2
b
```

### 주요 옵션

| 옵션 | 설명 |
|------|------|
| `-b LIST` | 바이트 위치 선택 |
| `-c LIST` | 문자 위치 선택 |
| `-f LIST` | 필드 선택 |
| `-d DELIM` | 필드 구분자 지정 (기본값: 탭) |

### 범위 지정 문법

| 문법 | 의미 |
|------|------|
| `N` | N번째 항목 |
| `N-` | N번째부터 끝까지 |
| `-M` | 처음부터 M번째까지 |
| `N-M` | N번째부터 M번째까지 |
| `N,M` | N번째와 M번째 |
| `N-M,P-Q` | 여러 범위 조합 |

### 예시

```bash
$ cat data.csv
name,age,city
Alice,30,Seoul
Bob,25,Busan

# 첫 번째 필드 (이름)
$ cut -d ',' -f 1 data.csv
name
Alice
Bob

# 첫 번째와 세 번째 필드
$ cut -d ',' -f 1,3 data.csv
name,city
Alice,Seoul
Bob,Busan

# 두 번째부터 끝까지
$ cut -d ',' -f 2- data.csv
age,city
30,Seoul
25,Busan
```

---

## 8.2 시작하기

```bash
$ cd ~/Rust-Book/projects
$ cargo new ch08-cutr
$ cd ch08-cutr
```

`Cargo.toml`:

```toml
[package]
name = "ch08-cutr"
version = "0.1.0"
edition = "2021"

[dependencies]
clap = { version = "4", features = ["derive"] }
csv = "1"
regex = "1"

[dev-dependencies]
assert_cmd = "2"
predicates = "3"
rand = "0.8"
```

새로운 크레이트:
- `csv`: CSV 파일 파싱 크레이트

---

## 8.2.1 범위 파싱하기

### Range 타입 정의

```rust
use std::ops::Range;

#[derive(Debug, Clone)]
enum Extract {
    Bytes(Vec<Range<usize>>),
    Chars(Vec<Range<usize>>),
    Fields(Vec<Range<usize>>),
}
```

### 범위 문자열 파싱

범위 문자열(`1,3-5,8-`)을 `Vec<Range<usize>>`로 변환합니다:

```rust
use regex::Regex;
use std::num::ParseIntError;

fn parse_range(range: &str) -> Result<Vec<Range<usize>>, String> {
    let range_re = Regex::new(r"^(\d+)-(\d+)$").unwrap();
    let single_re = Regex::new(r"^(\d+)$").unwrap();
    let start_re = Regex::new(r"^(\d+)-$").unwrap();
    let end_re = Regex::new(r"^-(\d+)$").unwrap();

    range
        .split(',')
        .map(|part| {
            if let Some(caps) = range_re.captures(part) {
                let start: usize = caps[1].parse().map_err(|e: ParseIntError| e.to_string())?;
                let end: usize = caps[2].parse().map_err(|e: ParseIntError| e.to_string())?;
                if start > end {
                    return Err(format!("Invalid range: {}-{}", start, end));
                }
                if start == 0 || end == 0 {
                    return Err("Positions start from 1, not 0".to_string());
                }
                Ok(start - 1..end)  // 0-based로 변환
            } else if let Some(caps) = single_re.captures(part) {
                let n: usize = caps[1].parse().map_err(|e: ParseIntError| e.to_string())?;
                if n == 0 {
                    return Err("Positions start from 1, not 0".to_string());
                }
                Ok(n - 1..n)  // 단일 값도 Range로
            } else if let Some(caps) = start_re.captures(part) {
                let start: usize = caps[1].parse().map_err(|e: ParseIntError| e.to_string())?;
                if start == 0 {
                    return Err("Positions start from 1, not 0".to_string());
                }
                Ok(start - 1..usize::MAX)  // 끝까지
            } else if let Some(caps) = end_re.captures(part) {
                let end: usize = caps[1].parse().map_err(|e: ParseIntError| e.to_string())?;
                if end == 0 {
                    return Err("Positions start from 1, not 0".to_string());
                }
                Ok(0..end)  // 처음부터
            } else {
                Err(format!("Invalid range: {}", part))
            }
        })
        .collect()
}
```

### 인덱싱 주의사항

`cut`의 위치는 1부터 시작하지만, Rust의 인덱스는 0부터 시작합니다:

```rust
// cut의 "1-3"은 첫 번째부터 세 번째 (1, 2, 3번 위치)
// Rust에서는 0..3 (인덱스 0, 1, 2)
```

---

## 8.2.2 바이트와 문자 추출

### 바이트 추출

```rust
fn extract_bytes(line: &str, ranges: &[Range<usize>]) -> String {
    let bytes = line.as_bytes();
    ranges
        .iter()
        .filter_map(|range| {
            let start = range.start;
            let end = range.end.min(bytes.len());
            if start < bytes.len() {
                Some(&bytes[start..end])
            } else {
                None
            }
        })
        .flatten()
        .cloned()
        .collect::<Vec<u8>>()
        .into_iter()
        .map(|b| b as char)
        .collect()
}
```

### 문자 추출

```rust
fn extract_chars(line: &str, ranges: &[Range<usize>]) -> String {
    let chars: Vec<char> = line.chars().collect();
    ranges
        .iter()
        .filter_map(|range| {
            let start = range.start;
            let end = range.end.min(chars.len());
            if start < chars.len() {
                Some(&chars[start..end])
            } else {
                None
            }
        })
        .flatten()
        .collect()
}
```

### 바이트 vs 문자의 차이

```rust
let text = "한글ABC";

// 바이트로 추출 (UTF-8에서 한글은 3바이트)
let bytes = text.as_bytes();
println!("Total bytes: {}", bytes.len());  // 9 (한:3 + 글:3 + A:1 + B:1 + C:1)

// 문자로 추출
let chars: Vec<char> = text.chars().collect();
println!("Total chars: {}", chars.len());  // 5
```

---

## 8.3 CSV 처리하기

### csv 크레이트 기본 사용법

```rust
use csv::{ReaderBuilder, WriterBuilder};

// CSV 읽기
let data = "name,age\nAlice,30";
let mut reader = ReaderBuilder::new()
    .has_headers(false)
    .from_reader(data.as_bytes());

for result in reader.records() {
    let record = result?;
    println!("{:?}", record);
}

// CSV 쓰기
let mut writer = WriterBuilder::new()
    .has_headers(false)
    .from_writer(vec![]);

writer.write_record(&["Alice", "30"])?;
```

### 필드 추출

```rust
use csv::StringRecord;

fn extract_fields(
    record: &StringRecord,
    ranges: &[Range<usize>],
) -> Vec<String> {
    ranges
        .iter()
        .filter_map(|range| {
            let start = range.start;
            let end = range.end.min(record.len());
            if start < record.len() {
                Some(
                    (start..end)
                        .filter_map(|i| record.get(i).map(String::from))
                        .collect::<Vec<String>>()
                )
            } else {
                None
            }
        })
        .flatten()
        .collect()
}
```

---

## 8.4 설루션

### 완성된 main.rs

```rust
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
```

---

## 8.5 ArgGroup 사용하기

clap의 `ArgGroup`은 인수들을 그룹으로 묶어 제약조건을 설정합니다:

```rust
#[command(group(ArgGroup::new("extract")
    .required(true)
    .args(["bytes", "chars", "fields"])))]
```

이 설정은:
- "extract"라는 그룹 생성
- `-b`, `-c`, `-f` 중 하나는 반드시 지정해야 함
- 하나만 지정 가능 (상호 배타적)

### conflicts_with_all과의 차이

```rust
// ArgGroup - 그룹 레벨의 제약
#[command(group(ArgGroup::new("mode").required(true).args(["a", "b"])))]

// conflicts_with_all - 개별 인수 레벨의 제약
#[arg(conflicts_with_all = ["other1", "other2"])]
```

---

## 8.6 이터레이터 체이닝

### 복잡한 변환 체인

```rust
fn extract_chars_elegant(line: &str, ranges: &[Range<usize>]) -> String {
    let chars: Vec<char> = line.chars().collect();

    ranges
        .iter()
        .flat_map(|range| {
            let start = range.start;
            let end = range.end.min(chars.len());
            if start < chars.len() {
                chars[start..end].iter().cloned().collect::<Vec<_>>()
            } else {
                vec![]
            }
        })
        .collect()
}
```

### 주요 이터레이터 메서드

```rust
let v = vec![1, 2, 3, 4, 5];

// map: 각 요소 변환
v.iter().map(|x| x * 2);  // [2, 4, 6, 8, 10]

// filter: 조건에 맞는 요소만
v.iter().filter(|x| **x > 2);  // [3, 4, 5]

// flat_map: map + flatten
vec![vec![1, 2], vec![3, 4]]
    .into_iter()
    .flat_map(|v| v)
    .collect::<Vec<_>>();  // [1, 2, 3, 4]

// filter_map: filter + map 결합
v.iter().filter_map(|x| {
    if *x > 2 { Some(x * 10) } else { None }
});  // [30, 40, 50]

// take_while: 조건이 참인 동안만
v.iter().take_while(|x| **x < 4);  // [1, 2, 3]

// skip_while: 조건이 참인 동안 건너뛰기
v.iter().skip_while(|x| **x < 3);  // [3, 4, 5]
```

---

## 8.7 테스트 작성

### tests/cli.rs

```rust
use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PRG: &str = "ch08-cutr";
const CSV: &str = "tests/inputs/data.csv";
const TSV: &str = "tests/inputs/data.tsv";

#[test]
fn usage() -> TestResult {
    for flag in &["-h", "--help"] {
        Command::cargo_bin(PRG)?
            .arg(flag)
            .assert()
            .stdout(predicate::str::contains("Usage"));
    }
    Ok(())
}

#[test]
fn requires_extract_option() -> TestResult {
    Command::cargo_bin(PRG)?
        .arg(CSV)
        .assert()
        .failure()
        .stderr(predicate::str::contains("required"));
    Ok(())
}

#[test]
fn csv_field_1() -> TestResult {
    let expected = fs::read_to_string("tests/expected/csv.f1.out")?;
    Command::cargo_bin(PRG)?
        .args(&[CSV, "-d", ",", "-f", "1"])
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn csv_field_1_3() -> TestResult {
    let expected = fs::read_to_string("tests/expected/csv.f1-3.out")?;
    Command::cargo_bin(PRG)?
        .args(&[CSV, "-d", ",", "-f", "1,3"])
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn tsv_field_2() -> TestResult {
    let expected = fs::read_to_string("tests/expected/tsv.f2.out")?;
    Command::cargo_bin(PRG)?
        .args(&[TSV, "-f", "2"])
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn bytes_1_5() -> TestResult {
    Command::cargo_bin(PRG)?
        .args(&["-b", "1-5"])
        .write_stdin("Hello World")
        .assert()
        .success()
        .stdout("Hello\n");
    Ok(())
}

#[test]
fn chars_7_11() -> TestResult {
    Command::cargo_bin(PRG)?
        .args(&["-c", "7-11"])
        .write_stdin("Hello World")
        .assert()
        .success()
        .stdout("World\n");
    Ok(())
}
```

---

## 8.8 한 걸음 더 나아가기

### 과제 1: 중복 제거 및 정렬

범위가 겹치거나 순서가 맞지 않을 때 처리:

```bash
$ echo "abcde" | cut -c 3,1,2  # 원본 cut: acb? (구현에 따라 다름)
$ echo "abcde" | cutr -c 3,1,2  # 우리 구현: ???
```

힌트: 범위를 정렬하고 병합하는 로직 추가

### 과제 2: --complement 옵션

선택된 범위의 보수 출력:

```bash
$ echo "abcde" | cut -c 2-4 --complement
ae
```

### 과제 3: --output-delimiter

출력 구분자 지정:

```bash
$ echo "a,b,c" | cut -d ',' -f 1,3 --output-delimiter=':'
a:c
```

---

## 요약

이번 장에서 배운 내용:

- **범위 파싱**: 정규표현식으로 `N-M` 형식의 범위 문자열 파싱
- **csv 크레이트**: CSV 파일 읽기/쓰기
- **ArgGroup**: clap에서 상호 배타적 인수 그룹 정의
- **이터레이터 체이닝**: `flat_map`, `filter_map` 등 고급 이터레이터 메서드
- **바이트 vs 문자**: UTF-8에서의 바이트와 문자 추출 차이

---

[이전 장: Chapter 7 - 찾아라: find](07-find.md)

[다음 장: Chapter 9 - 잡아라: grep](09-grep.md)
