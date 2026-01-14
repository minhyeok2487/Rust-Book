# Chapter 9: 잡아라 - grep

---

`grep`(Global Regular Expression Print)은 파일에서 패턴을 검색하는 강력한 유틸리티입니다. 정규표현식을 사용한 패턴 매칭과 여러 파일 검색을 배웁니다.

## 9.1 grep의 작동 방식

### 기본 사용법

```bash
# 파일에서 패턴 검색
$ grep "error" log.txt

# 여러 파일에서 검색
$ grep "TODO" *.rs

# 표준 입력에서 검색
$ cat log.txt | grep "error"
```

### 주요 옵션

| 옵션 | 설명 |
|------|------|
| `-i` | 대소문자 무시 |
| `-v` | 매칭되지 않는 줄 출력 |
| `-n` | 줄 번호 출력 |
| `-c` | 매칭된 줄 수만 출력 |
| `-r` | 재귀적 검색 |
| `-l` | 매칭된 파일 이름만 출력 |

### 예시

```bash
$ cat example.txt
Hello World
hello rust
HELLO GREP
goodbye

# 대소문자 무시
$ grep -i "hello" example.txt
Hello World
hello rust
HELLO GREP

# 줄 번호 포함
$ grep -n "hello" example.txt
2:hello rust

# 매칭되지 않는 줄
$ grep -v "hello" example.txt
Hello World
HELLO GREP
goodbye

# 매칭된 줄 수
$ grep -c "hello" example.txt
1
```

---

## 9.2 시작하기

```bash
$ cd ~/Rust-Book/projects
$ cargo new ch09-grepr
$ cd ch09-grepr
```

`Cargo.toml`:

```toml
[package]
name = "ch09-grepr"
version = "0.1.0"
edition = "2021"

[dependencies]
clap = { version = "4", features = ["derive"] }
regex = "1"
walkdir = "2"

[dev-dependencies]
assert_cmd = "2"
predicates = "3"
rand = "0.8"
```

---

## 9.2.1 인수 정의하기

```rust
use clap::Parser;
use regex::Regex;

#[derive(Parser, Debug)]
#[command(author, version, about = "Rust version of grep")]
struct Args {
    /// Search pattern (regex)
    pattern: Regex,

    /// Input file(s)
    #[arg(default_value = "-")]
    files: Vec<String>,

    /// Case insensitive
    #[arg(short = 'i', long)]
    insensitive: bool,

    /// Invert match
    #[arg(short = 'v', long)]
    invert_match: bool,

    /// Count matches
    #[arg(short = 'c', long)]
    count: bool,

    /// Recursive search
    #[arg(short = 'r', long)]
    recursive: bool,
}
```

### 대소문자 무시 옵션

`-i` 옵션은 검색 패턴에 대소문자 무시 플래그를 추가해야 합니다:

```rust
fn build_pattern(pattern: &str, insensitive: bool) -> MyResult<Regex> {
    let pattern = if insensitive {
        format!("(?i){}", pattern)
    } else {
        pattern.to_string()
    };
    Regex::new(&pattern).map_err(|e| e.into())
}
```

`(?i)`는 정규표현식에서 대소문자 무시 플래그입니다.

---

## 9.2.2 검색 로직 구현

### 단일 파일 검색

```rust
fn search_file(
    reader: impl BufRead,
    pattern: &Regex,
    invert: bool,
) -> Vec<(usize, String)> {
    reader
        .lines()
        .enumerate()
        .filter_map(|(line_num, line)| {
            let line = line.ok()?;
            let matches = pattern.is_match(&line);
            let include = if invert { !matches } else { matches };
            if include {
                Some((line_num + 1, line))
            } else {
                None
            }
        })
        .collect()
}
```

### 결과 출력

```rust
fn print_results(
    results: &[(usize, String)],
    filename: &str,
    show_filename: bool,
    count_only: bool,
) {
    if count_only {
        if show_filename {
            println!("{}:{}", filename, results.len());
        } else {
            println!("{}", results.len());
        }
    } else {
        for (line_num, line) in results {
            if show_filename {
                println!("{}:{}", filename, line);
            } else {
                println!("{}", line);
            }
        }
    }
}
```

---

## 9.3 정규표현식 심화

### 기본 패턴

```rust
use regex::Regex;

// 리터럴 매칭
let re = Regex::new(r"hello").unwrap();
assert!(re.is_match("hello world"));

// 대소문자 무시
let re = Regex::new(r"(?i)hello").unwrap();
assert!(re.is_match("HELLO"));

// 시작과 끝 앵커
let re = Regex::new(r"^hello").unwrap();  // 줄 시작
let re = Regex::new(r"world$").unwrap();  // 줄 끝

// 문자 클래스
let re = Regex::new(r"[aeiou]").unwrap();  // 모음
let re = Regex::new(r"[0-9]").unwrap();    // 숫자
let re = Regex::new(r"[^aeiou]").unwrap(); // 모음 아닌 것
```

### 메타 문자

```rust
// . - 임의의 문자
let re = Regex::new(r"h.llo").unwrap();
assert!(re.is_match("hello"));
assert!(re.is_match("hallo"));

// * - 0개 이상
let re = Regex::new(r"hel*o").unwrap();
assert!(re.is_match("heo"));
assert!(re.is_match("hello"));
assert!(re.is_match("helllo"));

// + - 1개 이상
let re = Regex::new(r"hel+o").unwrap();
assert!(!re.is_match("heo"));
assert!(re.is_match("hello"));

// ? - 0개 또는 1개
let re = Regex::new(r"colou?r").unwrap();
assert!(re.is_match("color"));
assert!(re.is_match("colour"));
```

### 그룹과 캡처

```rust
let re = Regex::new(r"(\w+)@(\w+)\.(\w+)").unwrap();
let text = "user@example.com";

if let Some(caps) = re.captures(text) {
    println!("Full: {}", &caps[0]);   // user@example.com
    println!("User: {}", &caps[1]);   // user
    println!("Domain: {}", &caps[2]); // example
    println!("TLD: {}", &caps[3]);    // com
}
```

### 명명된 캡처 그룹

```rust
let re = Regex::new(r"(?P<user>\w+)@(?P<domain>\w+\.\w+)").unwrap();
let text = "user@example.com";

if let Some(caps) = re.captures(text) {
    println!("User: {}", &caps["user"]);     // user
    println!("Domain: {}", &caps["domain"]); // example.com
}
```

---

## 9.4 재귀 검색 구현

### walkdir 사용

```rust
use walkdir::WalkDir;

fn find_files(paths: &[String], recursive: bool) -> Vec<String> {
    let mut files = Vec::new();

    for path in paths {
        if path == "-" {
            files.push("-".to_string());
        } else if recursive {
            for entry in WalkDir::new(path)
                .into_iter()
                .filter_map(|e| e.ok())
                .filter(|e| e.file_type().is_file())
            {
                files.push(entry.path().display().to_string());
            }
        } else {
            files.push(path.to_string());
        }
    }

    files
}
```

---

## 9.5 설루션

### 완성된 main.rs

```rust
use clap::Parser;
use regex::Regex;
use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use walkdir::WalkDir;

type MyResult<T> = Result<T, Box<dyn Error>>;

#[derive(Parser, Debug)]
#[command(author, version, about = "Rust version of grep")]
struct Args {
    /// Search pattern (regex)
    pattern: String,

    /// Input file(s)
    #[arg(default_value = "-")]
    files: Vec<String>,

    /// Case insensitive
    #[arg(short = 'i', long)]
    insensitive: bool,

    /// Invert match
    #[arg(short = 'v', long)]
    invert_match: bool,

    /// Count matches
    #[arg(short = 'c', long)]
    count: bool,

    /// Recursive search
    #[arg(short = 'r', long)]
    recursive: bool,
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}

fn run(args: Args) -> MyResult<()> {
    let pattern = build_pattern(&args.pattern, args.insensitive)?;
    let files = find_files(&args.files, args.recursive);
    let show_filename = files.len() > 1;

    for filename in &files {
        match open(filename) {
            Err(e) => eprintln!("{}: {}", filename, e),
            Ok(reader) => {
                let results = search(reader, &pattern, args.invert_match);
                print_results(&results, filename, show_filename, args.count);
            }
        }
    }

    Ok(())
}

fn build_pattern(pattern: &str, insensitive: bool) -> MyResult<Regex> {
    let pattern = if insensitive {
        format!("(?i){}", pattern)
    } else {
        pattern.to_string()
    };
    Regex::new(&pattern).map_err(|e| e.into())
}

fn find_files(paths: &[String], recursive: bool) -> Vec<String> {
    let mut files = Vec::new();

    for path in paths {
        if path == "-" {
            files.push("-".to_string());
        } else if recursive {
            for entry in WalkDir::new(path)
                .into_iter()
                .filter_map(|e| e.ok())
                .filter(|e| e.file_type().is_file())
            {
                files.push(entry.path().display().to_string());
            }
        } else {
            files.push(path.to_string());
        }
    }

    files
}

fn search(
    reader: impl BufRead,
    pattern: &Regex,
    invert: bool,
) -> Vec<String> {
    reader
        .lines()
        .filter_map(|line| {
            let line = line.ok()?;
            let matches = pattern.is_match(&line);
            let include = if invert { !matches } else { matches };
            if include {
                Some(line)
            } else {
                None
            }
        })
        .collect()
}

fn print_results(
    results: &[String],
    filename: &str,
    show_filename: bool,
    count_only: bool,
) {
    if count_only {
        if show_filename {
            println!("{}:{}", filename, results.len());
        } else {
            println!("{}", results.len());
        }
    } else {
        for line in results {
            if show_filename && filename != "-" {
                println!("{}:{}", filename, line);
            } else {
                println!("{}", line);
            }
        }
    }
}

fn open(filename: &str) -> MyResult<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?))),
    }
}
```

---

## 9.6 색상 출력 (ANSI 이스케이프 코드)

### 매칭된 텍스트 강조

```rust
fn highlight_matches(line: &str, pattern: &Regex) -> String {
    const RED: &str = "\x1b[31m";
    const RESET: &str = "\x1b[0m";

    pattern.replace_all(line, |caps: &regex::Captures| {
        format!("{}{}{}", RED, &caps[0], RESET)
    }).to_string()
}
```

### ANSI 색상 코드

| 코드 | 색상 |
|------|------|
| `\x1b[30m` | 검정 |
| `\x1b[31m` | 빨강 |
| `\x1b[32m` | 초록 |
| `\x1b[33m` | 노랑 |
| `\x1b[34m` | 파랑 |
| `\x1b[0m` | 리셋 |

---

## 9.7 테스트 작성

### tests/cli.rs

```rust
use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PRG: &str = "ch09-grepr";
const BUSTLE: &str = "tests/inputs/bustle.txt";
const EMPTY: &str = "tests/inputs/empty.txt";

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
fn invalid_pattern() -> TestResult {
    Command::cargo_bin(PRG)?
        .arg("[invalid")
        .assert()
        .failure();
    Ok(())
}

#[test]
fn bustle_the() -> TestResult {
    Command::cargo_bin(PRG)?
        .args(&["The", BUSTLE])
        .assert()
        .success()
        .stdout(predicate::str::contains("The bustle in a house"));
    Ok(())
}

#[test]
fn bustle_the_i() -> TestResult {
    let output = Command::cargo_bin(PRG)?
        .args(&["-i", "the", BUSTLE])
        .assert()
        .success();

    let stdout = String::from_utf8(output.get_output().stdout.clone())?;
    assert!(stdout.lines().count() > 1);
    Ok(())
}

#[test]
fn bustle_count() -> TestResult {
    Command::cargo_bin(PRG)?
        .args(&["-c", "the", BUSTLE])
        .assert()
        .success()
        .stdout("1\n");
    Ok(())
}

#[test]
fn bustle_invert() -> TestResult {
    let output = Command::cargo_bin(PRG)?
        .args(&["-v", "The", BUSTLE])
        .assert()
        .success();

    let stdout = String::from_utf8(output.get_output().stdout.clone())?;
    assert!(!stdout.contains("The bustle"));
    Ok(())
}

#[test]
fn empty_file() -> TestResult {
    Command::cargo_bin(PRG)?
        .args(&["pattern", EMPTY])
        .assert()
        .success()
        .stdout("");
    Ok(())
}
```

---

## 9.8 한 걸음 더 나아가기

### 과제 1: -n 옵션 (줄 번호)

매칭된 줄의 번호를 함께 출력:

```bash
$ grep -n "the" file.txt
2:The quick brown fox
5:over the lazy dog
```

### 과제 2: -l 옵션 (파일 이름만)

매칭된 파일의 이름만 출력:

```bash
$ grep -l "error" *.log
error.log
system.log
```

### 과제 3: 컨텍스트 출력

`-A`, `-B`, `-C` 옵션으로 매칭된 줄 주변 컨텍스트 출력:

```bash
$ grep -A 2 "error" log.txt  # 매칭 후 2줄
$ grep -B 2 "error" log.txt  # 매칭 전 2줄
$ grep -C 2 "error" log.txt  # 전후 2줄
```

---

## 요약

이번 장에서 배운 내용:

- **정규표현식**: 패턴 매칭, 캡처 그룹, 플래그
- **대소문자 무시**: `(?i)` 플래그로 패턴 수정
- **재귀 검색**: walkdir과 조합한 다중 파일 검색
- **ANSI 이스케이프**: 터미널 색상 출력
- **이터레이터**: `filter_map`으로 조건부 변환

---

[이전 장: Chapter 8 - 촌철살인: cut](08-cut.md)

[다음 장: Chapter 10 - 공통분모: comm](10-comm.md)
