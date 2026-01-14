# Chapter 6: 유일무이의 소굴 - uniq

---

`uniq`는 연속된 중복 줄을 제거하거나 세는 유틸리티입니다. 간단해 보이지만 파일 쓰기, 테스트 기법, 그리고 이터레이터의 고급 활용을 배웁니다.

## 6.1 uniq의 작동 방식

### 기본 사용법

```bash
$ cat cities.txt
Seoul
Seoul
Busan
Seoul
Daegu
Daegu

$ uniq cities.txt
Seoul
Busan
Seoul
Daegu
```

주의: `uniq`는 **연속된** 중복만 제거합니다. 위 예제에서 "Seoul"이 두 번 나타나는데, 이는 "Busan" 뒤에 다시 "Seoul"이 나오기 때문입니다. 모든 중복을 제거하려면 먼저 `sort`를 사용해야 합니다:

```bash
$ sort cities.txt | uniq
Busan
Daegu
Seoul
```

### 주요 옵션

| 옵션 | 설명 |
|------|------|
| `-c` | 각 줄의 발생 횟수 출력 |
| `-d` | 중복된 줄만 출력 |
| `-u` | 중복되지 않은 줄만 출력 |
| `-i` | 대소문자 무시 |

### 옵션 사용 예시

```bash
$ cat data.txt
apple
Apple
APPLE
banana
cherry
cherry

# 횟수 세기
$ uniq -c data.txt
      1 apple
      1 Apple
      1 APPLE
      1 banana
      2 cherry

# 대소문자 무시하고 횟수 세기
$ uniq -c -i data.txt
      3 apple
      1 banana
      2 cherry

# 중복된 줄만
$ uniq -d data.txt
cherry

# 중복되지 않은 줄만
$ uniq -u data.txt
apple
Apple
APPLE
banana
```

---

## 6.2 시작하기

```bash
$ cd ~/Rust-Book/projects
$ cargo new ch06-uniqr
$ cd ch06-uniqr
```

`Cargo.toml`:

```toml
[package]
name = "ch06-uniqr"
version = "0.1.0"
edition = "2021"

[dependencies]
clap = { version = "4", features = ["derive"] }

[dev-dependencies]
assert_cmd = "2"
predicates = "3"
tempfile = "3"
```

이번에 새로 추가된 크레이트:
- `tempfile`: 테스트용 임시 파일을 생성하고 자동으로 정리해주는 크레이트

---

## 6.2.1 인수 정의하기

```rust
use clap::Parser;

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
```

`out_file`이 `Option<String>`인 이유:
- 출력 파일이 지정되지 않으면 표준 출력으로 출력
- `None`이면 stdout, `Some(path)`이면 파일로 쓰기

---

## 6.2.2 파일 입출력 추상화

### 입력 열기

```rust
use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn open(filename: &str) -> MyResult<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?))),
    }
}
```

### 출력 열기

```rust
use std::io::Write;

fn create_output(filename: &Option<String>) -> MyResult<Box<dyn Write>> {
    match filename {
        Some(name) => Ok(Box::new(File::create(name)?)),
        None => Ok(Box::new(io::stdout())),
    }
}
```

여기서 `Box<dyn Write>` 트레이트 객체를 반환합니다. `Write` 트레이트는 `write!` 매크로로 쓸 수 있는 모든 타입에 구현되어 있습니다.

---

## 6.2.3 핵심 로직 구현

### 연속 중복 제거 알고리즘

```rust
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
```

### 알고리즘 설명

1. **이전 줄 저장**: `prev_line`에 이전에 읽은 줄을 저장
2. **비교**: 현재 줄과 이전 줄이 다르면:
   - 이전 줄 출력 (count와 함께 또는 없이)
   - 이전 줄을 현재 줄로 업데이트
   - count 초기화
3. **카운트 증가**: 같은 줄이 계속되면 count만 증가
4. **마지막 줄 처리**: 루프 종료 후 마지막 그룹 출력

### `trim_end()` 사용 이유

```rust
if line.trim_end() != prev_line.trim_end() {
```

줄 끝의 개행 문자(`\n` 또는 `\r\n`)를 제거하고 비교합니다. 파일의 마지막 줄에는 개행 문자가 없을 수 있기 때문입니다.

---

## 6.3 클로저(Closure) 심화

### 클로저란?

클로저는 주변 환경을 캡처할 수 있는 익명 함수입니다:

```rust
let x = 5;
let add_x = |n| n + x;  // x를 캡처
println!("{}", add_x(10));  // 15
```

### 캡처 방식

클로저는 세 가지 방식으로 환경을 캡처할 수 있습니다:

```rust
// 1. 불변 참조로 캡처 (Fn)
let name = String::from("Rust");
let greet = || println!("Hello, {}!", name);
greet();
// name은 여전히 사용 가능

// 2. 가변 참조로 캡처 (FnMut)
let mut count = 0;
let mut increment = || count += 1;
increment();
increment();
// count는 2

// 3. 소유권 이동으로 캡처 (FnOnce)
let name = String::from("Rust");
let consume = move || {
    let s = name;  // 소유권 이동
    println!("{}", s);
};
consume();
// name은 더 이상 사용 불가
```

### uniqr에서의 클로저

```rust
let mut print_line = |count: u64, line: &str| -> MyResult<()> {
    if count > 0 {
        if args.count {  // args를 불변 참조로 캡처
            write!(writer, "{:4} {}", count, line)?;  // writer를 가변 참조로 캡처
        } else {
            write!(writer, "{}", line)?;
        }
    }
    Ok(())
};
```

이 클로저는:
- `args.count`를 불변 참조로 캡처 (읽기만 함)
- `writer`를 가변 참조로 캡처 (쓰기를 해야 함)

---

## 6.4 파일 쓰기

### Write 트레이트

`std::io::Write` 트레이트는 바이트를 쓸 수 있는 타입에 구현됩니다:

```rust
use std::io::Write;

// 파일에 쓰기
let mut file = File::create("output.txt")?;
file.write_all(b"Hello, World!")?;

// 버퍼에 쓰기
let mut buffer = Vec::new();
write!(buffer, "The answer is {}", 42)?;

// stdout에 쓰기
let mut stdout = io::stdout();
writeln!(stdout, "Hello")?;
```

### write! vs writeln!

```rust
write!(f, "no newline")?;    // 개행 없음
writeln!(f, "with newline")?;  // 개행 포함
```

### 버퍼링된 쓰기

대량의 데이터를 쓸 때는 `BufWriter`를 사용하면 성능이 향상됩니다:

```rust
use std::io::BufWriter;

let file = File::create("output.txt")?;
let mut writer = BufWriter::new(file);
writeln!(writer, "Line 1")?;
writeln!(writer, "Line 2")?;
writer.flush()?;  // 버퍼 내용을 파일에 쓰기
```

---

## 6.5 테스트 전략

### 임시 파일 사용하기

`tempfile` 크레이트를 사용하면 테스트용 임시 파일을 쉽게 만들 수 있습니다:

```rust
use tempfile::NamedTempFile;

#[test]
fn test_with_tempfile() -> TestResult {
    let mut temp = NamedTempFile::new()?;
    writeln!(temp, "test data")?;

    // 임시 파일 경로 얻기
    let path = temp.path().to_str().unwrap();

    // 테스트 실행
    Command::cargo_bin("ch06-uniqr")?
        .arg(path)
        .assert()
        .success();

    // temp가 스코프를 벗어나면 자동 삭제
    Ok(())
}
```

### 출력 파일 테스트

```rust
#[test]
fn test_output_file() -> TestResult {
    let input = "tests/inputs/data.txt";
    let output = NamedTempFile::new()?;
    let output_path = output.path().to_str().unwrap();

    Command::cargo_bin("ch06-uniqr")?
        .args(&[input, output_path])
        .assert()
        .success();

    // 출력 파일 내용 검증
    let actual = fs::read_to_string(output_path)?;
    let expected = fs::read_to_string("tests/expected/data.txt.out")?;
    assert_eq!(actual, expected);

    Ok(())
}
```

---

## 6.6 설루션

### 완성된 main.rs

```rust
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
```

---

## 6.7 -i 옵션 추가하기 (대소문자 무시)

### 인수 추가

```rust
#[derive(Parser, Debug)]
struct Args {
    // ... 기존 필드들 ...

    /// Case insensitive comparison
    #[arg(short = 'i', long)]
    ignore_case: bool,
}
```

### 비교 로직 수정

```rust
fn compare_lines(line1: &str, line2: &str, ignore_case: bool) -> bool {
    if ignore_case {
        line1.trim_end().to_lowercase() == line2.trim_end().to_lowercase()
    } else {
        line1.trim_end() == line2.trim_end()
    }
}

// run 함수 내에서 사용
if !compare_lines(&line, &prev_line, args.ignore_case) {
    print_line(count, &prev_line)?;
    prev_line = line.clone();
    count = 0;
}
```

---

## 6.8 테스트 코드 작성

### tests/cli.rs

```rust
use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::NamedTempFile;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PRG: &str = "ch06-uniqr";
const CITIES: &str = "tests/inputs/cities.txt";
const SKIP: &str = "tests/inputs/skip.txt";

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
fn cities_default() -> TestResult {
    let expected = fs::read_to_string("tests/expected/cities.txt.out")?;
    Command::cargo_bin(PRG)?
        .arg(CITIES)
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn cities_count() -> TestResult {
    let expected = fs::read_to_string("tests/expected/cities.txt.c.out")?;
    Command::cargo_bin(PRG)?
        .args(&["-c", CITIES])
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn skip_default() -> TestResult {
    let expected = fs::read_to_string("tests/expected/skip.txt.out")?;
    Command::cargo_bin(PRG)?
        .arg(SKIP)
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn output_file() -> TestResult {
    let output = NamedTempFile::new()?;
    let output_path = output.path().to_str().unwrap();

    Command::cargo_bin(PRG)?
        .args(&[CITIES, output_path])
        .assert()
        .success()
        .stdout("");

    let actual = fs::read_to_string(output_path)?;
    let expected = fs::read_to_string("tests/expected/cities.txt.out")?;
    assert_eq!(actual, expected);

    Ok(())
}

#[test]
fn stdin_input() -> TestResult {
    let input = fs::read_to_string(CITIES)?;
    let expected = fs::read_to_string("tests/expected/cities.txt.out")?;

    Command::cargo_bin(PRG)?
        .write_stdin(input)
        .assert()
        .success()
        .stdout(expected);

    Ok(())
}
```

---

## 6.9 한 걸음 더 나아가기

### 과제 1: -d와 -u 옵션

- `-d`: 중복된 줄만 출력 (원본 uniq의 동작)
- `-u`: 중복되지 않은 줄만 출력

힌트: 줄을 출력하기 전에 count를 확인하세요.

```rust
#[arg(short = 'd', long)]
duplicates_only: bool,

#[arg(short = 'u', long)]
unique_only: bool,

// print_line 내에서
if args.duplicates_only && count <= 1 {
    return Ok(());
}
if args.unique_only && count > 1 {
    return Ok(());
}
```

### 과제 2: 필드 건너뛰기

`-f N` 옵션으로 처음 N개의 필드를 무시하고 비교하는 기능을 구현해 보세요.

```bash
$ cat data.txt
A apple
B apple
C banana

$ uniq -f 1 data.txt
A apple
C banana
```

### 과제 3: 성능 개선

큰 파일을 처리할 때 메모리 사용을 최적화해 보세요:
- `String::clone()` 대신 `std::mem::swap()` 사용
- 불필요한 할당 줄이기

```rust
// 비효율적
prev_line = line.clone();

// 효율적
std::mem::swap(&mut prev_line, &mut line);
```

---

## 요약

이번 장에서 배운 내용:

- **클로저**: 환경을 캡처하는 익명 함수, 세 가지 캡처 방식 (Fn, FnMut, FnOnce)
- **파일 쓰기**: `Write` 트레이트, `write!` 매크로, `BufWriter`
- **테스트 기법**: `tempfile` 크레이트로 임시 파일 생성, 출력 파일 검증
- **문자열 처리**: `trim_end()`로 줄 끝 공백 제거, 대소문자 무시 비교
- **메모리 최적화**: `std::mem::swap()`으로 불필요한 복사 방지

---

[이전 장: Chapter 5 - 어머니께 전할 말: wc](05-wc.md)

[다음 장: Chapter 7 - 찾아라: find](07-find.md)
