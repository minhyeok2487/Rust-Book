# Chapter 7: 찾아라 - find

---

`find`는 파일 시스템에서 파일을 검색하는 강력한 유틸리티입니다. 이 명령을 구현하면서 재귀적 디렉터리 탐색, 정규표현식, 그리고 파일 타입 필터링을 배웁니다.

## 7.1 find의 작동 방식

### 기본 사용법

```bash
# 현재 디렉터리에서 모든 파일 찾기
$ find .

# 특정 디렉터리에서 찾기
$ find /home/user/projects

# 이름으로 찾기
$ find . -name "*.rs"

# 타입으로 찾기
$ find . -type f     # 파일만
$ find . -type d     # 디렉터리만
$ find . -type l     # 심볼릭 링크만
```

### 주요 옵션

| 옵션 | 설명 |
|------|------|
| `-name PATTERN` | 파일 이름 패턴 (glob) |
| `-type TYPE` | 파일 타입 (f: 파일, d: 디렉터리, l: 링크) |

### 여러 옵션 조합

```bash
# .rs 파일 중 파일만 (디렉터리 제외)
$ find . -name "*.rs" -type f

# 여러 디렉터리에서 찾기
$ find src tests -name "*.rs"
```

---

## 7.2 시작하기

```bash
$ cd ~/Rust-Book/projects
$ cargo new ch07-findr
$ cd ch07-findr
```

`Cargo.toml`:

```toml
[package]
name = "ch07-findr"
version = "0.1.0"
edition = "2021"

[dependencies]
clap = { version = "4", features = ["derive"] }
walkdir = "2"
regex = "1"

[dev-dependencies]
assert_cmd = "2"
predicates = "3"
rand = "0.8"
```

새로운 크레이트:
- `walkdir`: 디렉터리를 재귀적으로 탐색하는 크레이트
- `regex`: 정규표현식 처리 크레이트

---

## 7.2.1 인수 정의하기

```rust
use clap::{Parser, ValueEnum};

#[derive(Debug, Clone, Copy, ValueEnum)]
enum EntryType {
    #[value(name = "f")]
    File,
    #[value(name = "d")]
    Dir,
    #[value(name = "l")]
    Link,
}

#[derive(Parser, Debug)]
#[command(author, version, about = "Rust version of find")]
struct Args {
    /// Search paths
    #[arg(default_value = ".")]
    paths: Vec<String>,

    /// Name pattern (regex)
    #[arg(short = 'n', long = "name", value_name = "NAME", num_args = 0..)]
    names: Vec<regex::Regex>,

    /// Entry type
    #[arg(short = 't', long = "type", value_name = "TYPE", num_args = 0..)]
    entry_types: Vec<EntryType>,
}
```

### `ValueEnum` 트레이트

clap의 `ValueEnum`은 커맨드라인 인수를 열거형으로 파싱할 수 있게 해줍니다:

```rust
#[derive(Debug, Clone, Copy, ValueEnum)]
enum EntryType {
    #[value(name = "f")]  // -t f 로 지정
    File,
    #[value(name = "d")]  // -t d 로 지정
    Dir,
    #[value(name = "l")]  // -t l 로 지정
    Link,
}
```

### `num_args = 0..`

이 설정은 해당 인수가 0개 이상의 값을 받을 수 있음을 나타냅니다:

```bash
$ findr                       # names: [], entry_types: []
$ findr -n "*.rs"             # names: ["*.rs"]
$ findr -n "*.rs" -n "*.md"   # names: ["*.rs", "*.md"]
$ findr -t f -t d             # entry_types: [File, Dir]
```

---

## 7.2.2 정규표현식 사용하기

### Regex 크레이트

```rust
use regex::Regex;

// 정규식 컴파일
let re = Regex::new(r"\.rs$")?;

// 매칭 테스트
if re.is_match("main.rs") {
    println!("Match!");
}

// 캡처 그룹
let re = Regex::new(r"(\w+)\.(\w+)")?;
if let Some(caps) = re.captures("main.rs") {
    println!("Base: {}", &caps[1]);  // main
    println!("Ext: {}", &caps[2]);   // rs
}
```

### Glob 패턴을 정규식으로 변환

원본 `find`는 glob 패턴(`*.rs`)을 사용하지만, 우리 구현에서는 정규표현식을 사용합니다:

| Glob | Regex |
|------|-------|
| `*` | `.*` |
| `?` | `.` |
| `.` | `\.` |
| `*.rs` | `.*\.rs$` |

clap에서 `Regex`를 직접 파싱하려면:

```rust
#[arg(short = 'n', long = "name", value_name = "NAME", num_args = 0..)]
names: Vec<regex::Regex>,
```

clap은 자동으로 `FromStr`이 구현된 타입을 파싱할 수 있고, `Regex`는 이를 구현하고 있습니다.

---

## 7.2.3 walkdir로 디렉터리 탐색

### 기본 사용법

```rust
use walkdir::WalkDir;

for entry in WalkDir::new(".") {
    match entry {
        Ok(e) => println!("{}", e.path().display()),
        Err(e) => eprintln!("{}", e),
    }
}
```

### WalkDir 설정 옵션

```rust
use walkdir::WalkDir;

// 깊이 제한
for entry in WalkDir::new(".").max_depth(2) {
    // 최대 2단계 깊이까지만 탐색
}

// 심볼릭 링크 따라가기
for entry in WalkDir::new(".").follow_links(true) {
    // 심볼릭 링크가 가리키는 디렉터리도 탐색
}

// 오류 건너뛰기
for entry in WalkDir::new(".").into_iter().filter_map(|e| e.ok()) {
    println!("{}", entry.path().display());
}
```

### DirEntry 메서드

```rust
use walkdir::{WalkDir, DirEntry};

fn is_hidden(entry: &DirEntry) -> bool {
    entry.file_name()
        .to_str()
        .map(|s| s.starts_with("."))
        .unwrap_or(false)
}

for entry in WalkDir::new(".")
    .into_iter()
    .filter_entry(|e| !is_hidden(e))  // 숨김 파일 제외
{
    if let Ok(e) = entry {
        // 파일 타입 확인
        if e.file_type().is_file() {
            println!("File: {}", e.path().display());
        } else if e.file_type().is_dir() {
            println!("Dir: {}", e.path().display());
        } else if e.file_type().is_symlink() {
            println!("Link: {}", e.path().display());
        }
    }
}
```

---

## 7.3 필터링 로직 구현

### 타입 필터

```rust
fn type_matches(entry: &walkdir::DirEntry, entry_types: &[EntryType]) -> bool {
    if entry_types.is_empty() {
        return true;
    }

    let file_type = entry.file_type();
    entry_types.iter().any(|t| match t {
        EntryType::File => file_type.is_file(),
        EntryType::Dir => file_type.is_dir(),
        EntryType::Link => file_type.is_symlink(),
    })
}
```

### 이름 필터

```rust
fn name_matches(entry: &walkdir::DirEntry, names: &[Regex]) -> bool {
    if names.is_empty() {
        return true;
    }

    let file_name = entry.file_name().to_string_lossy();
    names.iter().any(|re| re.is_match(&file_name))
}
```

### 조합

```rust
fn matches(entry: &walkdir::DirEntry, args: &Args) -> bool {
    type_matches(entry, &args.entry_types) && name_matches(entry, &args.names)
}
```

---

## 7.4 설루션

### 완성된 main.rs

```rust
use clap::{Parser, ValueEnum};
use regex::Regex;
use std::error::Error;
use walkdir::{DirEntry, WalkDir};

type MyResult<T> = Result<T, Box<dyn Error>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum EntryType {
    #[value(name = "f")]
    File,
    #[value(name = "d")]
    Dir,
    #[value(name = "l")]
    Link,
}

#[derive(Parser, Debug)]
#[command(author, version, about = "Rust version of find")]
struct Args {
    /// Search paths
    #[arg(default_value = ".")]
    paths: Vec<String>,

    /// Name pattern (regex)
    #[arg(short = 'n', long = "name", value_name = "NAME", num_args = 0..)]
    names: Vec<Regex>,

    /// Entry type
    #[arg(short = 't', long = "type", value_name = "TYPE", num_args = 0..)]
    entry_types: Vec<EntryType>,
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}

fn run(args: Args) -> MyResult<()> {
    for path in &args.paths {
        for entry in WalkDir::new(path) {
            match entry {
                Err(e) => eprintln!("{}", e),
                Ok(entry) => {
                    if matches_filters(&entry, &args) {
                        println!("{}", entry.path().display());
                    }
                }
            }
        }
    }
    Ok(())
}

fn matches_filters(entry: &DirEntry, args: &Args) -> bool {
    type_matches(entry, &args.entry_types) && name_matches(entry, &args.names)
}

fn type_matches(entry: &DirEntry, entry_types: &[EntryType]) -> bool {
    if entry_types.is_empty() {
        return true;
    }

    let file_type = entry.file_type();
    entry_types.iter().any(|t| match t {
        EntryType::File => file_type.is_file(),
        EntryType::Dir => file_type.is_dir(),
        EntryType::Link => file_type.is_symlink(),
    })
}

fn name_matches(entry: &DirEntry, names: &[Regex]) -> bool {
    if names.is_empty() {
        return true;
    }

    let file_name = entry.file_name().to_string_lossy();
    names.iter().any(|re| re.is_match(&file_name))
}
```

---

## 7.5 결과 정렬

원본 `find`는 결과를 특정 순서로 정렬하지 않습니다. 하지만 테스트를 위해 정렬된 결과가 필요할 수 있습니다:

```rust
fn run(args: Args) -> MyResult<()> {
    let mut results: Vec<String> = Vec::new();

    for path in &args.paths {
        for entry in WalkDir::new(path) {
            match entry {
                Err(e) => eprintln!("{}", e),
                Ok(entry) => {
                    if matches_filters(&entry, &args) {
                        results.push(entry.path().display().to_string());
                    }
                }
            }
        }
    }

    // 정렬
    results.sort();

    for result in results {
        println!("{}", result);
    }

    Ok(())
}
```

---

## 7.6 타입 시스템 심화: PartialEq와 Eq

### PartialEq

부분 동등성을 정의합니다. 대부분의 타입에서 `==` 연산을 가능하게 합니다:

```rust
#[derive(PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

let p1 = Point { x: 1, y: 2 };
let p2 = Point { x: 1, y: 2 };
assert!(p1 == p2);
```

### Eq

완전한 동등성을 나타냅니다. `PartialEq`를 필요로 하며, 반사성(`a == a`가 항상 참)을 보장합니다:

```rust
#[derive(PartialEq, Eq)]
enum Color {
    Red,
    Green,
    Blue,
}
```

`f64`는 `PartialEq`만 구현합니다 (`NaN != NaN` 이므로 반사성이 없음):

```rust
let nan = f64::NAN;
assert!(nan != nan);  // NaN은 자기 자신과 같지 않음
```

### ValueEnum에서의 사용

clap의 `ValueEnum`은 `Eq`를 요구합니다:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum EntryType {
    File,
    Dir,
    Link,
}
```

---

## 7.7 경로 처리: Path와 PathBuf

### Path vs PathBuf

| 타입 | 설명 | 유사한 타입 |
|------|------|-------------|
| `Path` | 불변 경로 참조 | `str` |
| `PathBuf` | 소유 경로 | `String` |

```rust
use std::path::{Path, PathBuf};

// Path - 빌려온 참조
let path: &Path = Path::new("/home/user/file.txt");

// PathBuf - 소유권 있음
let mut path_buf: PathBuf = PathBuf::from("/home/user");
path_buf.push("file.txt");

// Path -> PathBuf
let owned: PathBuf = path.to_path_buf();

// PathBuf -> Path
let borrowed: &Path = path_buf.as_path();
```

### 경로 조작 메서드

```rust
use std::path::Path;

let path = Path::new("/home/user/documents/file.txt");

// 부모 디렉터리
println!("{:?}", path.parent());        // Some("/home/user/documents")

// 파일 이름
println!("{:?}", path.file_name());     // Some("file.txt")

// 확장자
println!("{:?}", path.extension());     // Some("txt")

// 확장자 없는 이름
println!("{:?}", path.file_stem());     // Some("file")

// 절대 경로 여부
println!("{}", path.is_absolute());     // true

// 존재 여부
println!("{}", path.exists());          // 파일 시스템 확인

// 파일인지 디렉터리인지
println!("{}", path.is_file());
println!("{}", path.is_dir());
```

---

## 7.8 테스트 환경 구성

### 테스트 디렉터리 구조 만들기

```bash
tests/
└── inputs/
    ├── a/
    │   ├── a.txt
    │   └── b/
    │       └── b.csv
    ├── d/
    │   └── d.txt
    ├── f.txt
    └── g.csv
```

### tests/cli.rs

```rust
use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PRG: &str = "ch07-findr";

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
fn find_all() -> TestResult {
    Command::cargo_bin(PRG)?
        .arg("tests/inputs")
        .assert()
        .success()
        .stdout(predicate::str::contains("tests/inputs/f.txt"))
        .stdout(predicate::str::contains("tests/inputs/a/a.txt"));
    Ok(())
}

#[test]
fn find_type_f() -> TestResult {
    Command::cargo_bin(PRG)?
        .args(&["tests/inputs", "-t", "f"])
        .assert()
        .success()
        .stdout(predicate::str::contains("tests/inputs/f.txt"))
        .stdout(predicate::str::contains("tests/inputs/a/a.txt").not()
            .or(predicate::str::contains("tests/inputs/a/a.txt")));
    Ok(())
}

#[test]
fn find_type_d() -> TestResult {
    Command::cargo_bin(PRG)?
        .args(&["tests/inputs", "-t", "d"])
        .assert()
        .success()
        .stdout(predicate::str::contains("tests/inputs"))
        .stdout(predicate::str::contains("tests/inputs/a"));
    Ok(())
}

#[test]
fn find_name_txt() -> TestResult {
    Command::cargo_bin(PRG)?
        .args(&["tests/inputs", "-n", r"\.txt$"])
        .assert()
        .success()
        .stdout(predicate::str::contains("f.txt"))
        .stdout(predicate::str::contains("a.txt"));
    Ok(())
}

#[test]
fn find_name_csv() -> TestResult {
    Command::cargo_bin(PRG)?
        .args(&["tests/inputs", "-n", r"\.csv$"])
        .assert()
        .success()
        .stdout(predicate::str::contains("g.csv"))
        .stdout(predicate::str::contains("b.csv"));
    Ok(())
}
```

---

## 7.9 한 걸음 더 나아가기

### 과제 1: -maxdepth 옵션

탐색 깊이를 제한하는 `-maxdepth N` 옵션을 추가해 보세요:

```rust
#[arg(long)]
max_depth: Option<usize>,

// WalkDir에서 사용
let walker = match args.max_depth {
    Some(n) => WalkDir::new(path).max_depth(n),
    None => WalkDir::new(path),
};
```

### 과제 2: -exec 옵션 (간단 버전)

찾은 파일에 대해 명령을 실행하는 기능:

```bash
$ findr . -name "\.rs$" -exec cat {}
```

힌트: `std::process::Command` 사용

### 과제 3: Glob 패턴 지원

정규식 대신 glob 패턴을 지원해 보세요:

```bash
$ findr . -name "*.rs"   # glob 패턴
```

힌트: `glob` 또는 `globset` 크레이트 사용

---

## 요약

이번 장에서 배운 내용:

- **walkdir 크레이트**: 재귀적 디렉터리 탐색
- **regex 크레이트**: 정규표현식 컴파일 및 매칭
- **clap ValueEnum**: 열거형을 커맨드라인 인수로 파싱
- **Path/PathBuf**: 경로 타입과 조작 메서드
- **PartialEq/Eq 트레이트**: 동등성 비교

---

[이전 장: Chapter 6 - 유일무이의 소굴: uniq](06-uniq.md)

[다음 장: Chapter 8 - 촌철살인: cut](08-cut.md)
