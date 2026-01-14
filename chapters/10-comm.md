# Chapter 10: 공통분모 - comm

---

`comm`은 두 개의 정렬된 파일을 비교하여 공통 줄과 고유한 줄을 구분하는 유틸리티입니다. 파일 비교, 이터레이터 조작, 그리고 정렬된 데이터 처리를 배웁니다.

## 10.1 comm의 작동 방식

### 기본 사용법

```bash
$ cat file1.txt
apple
banana
cherry

$ cat file2.txt
banana
date
elderberry

$ comm file1.txt file2.txt
apple
		banana
cherry
	date
	elderberry
```

출력은 세 개의 열로 구성됩니다:
- **열 1**: 첫 번째 파일에만 있는 줄
- **열 2**: 두 번째 파일에만 있는 줄
- **열 3**: 두 파일 모두에 있는 줄 (공통)

### 주요 옵션

| 옵션 | 설명 |
|------|------|
| `-1` | 첫 번째 열 숨기기 (file1에만 있는 줄) |
| `-2` | 두 번째 열 숨기기 (file2에만 있는 줄) |
| `-3` | 세 번째 열 숨기기 (공통 줄) |

### 예시

```bash
# 공통 줄만 표시
$ comm -12 file1.txt file2.txt
banana

# file1에만 있는 줄
$ comm -23 file1.txt file2.txt
apple
cherry

# file2에만 있는 줄
$ comm -13 file1.txt file2.txt
date
elderberry
```

---

## 10.2 시작하기

```bash
$ cd ~/Rust-Book/projects
$ cargo new ch10-commr
$ cd ch10-commr
```

`Cargo.toml`:

```toml
[package]
name = "ch10-commr"
version = "0.1.0"
edition = "2021"

[dependencies]
clap = { version = "4", features = ["derive"] }

[dev-dependencies]
assert_cmd = "2"
predicates = "3"
```

---

## 10.3 설루션

### 완성된 main.rs

```rust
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

    let col_sep = if args.suppress_col1 || args.suppress_col2 { "" } else { "\t" };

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
```

---

## 요약

이번 장에서 배운 내용:

- **Peekable 이터레이터**: `peek()`로 다음 요소 미리 보기
- **std::cmp::Ordering**: 비교 결과를 열거형으로 처리
- **정렬된 데이터 병합**: 두 정렬된 리스트를 효율적으로 비교

---

[이전 장: Chapter 9 - 잡아라: grep](09-grep.md)

[다음 장: Chapter 11 - 꼬리: tail](11-tail.md)
