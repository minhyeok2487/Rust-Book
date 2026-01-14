# Chapter 3: 캣워크 위에서 - cat

---

`cat` 명령은 파일의 내용을 출력하는 기본적인 유닉스 도구입니다. "concatenate"(연결하다)의 줄임말로, 여러 파일을 연결해서 출력할 수 있습니다. 이 장에서는 파일 읽기, `Result`와 `Option` 타입, `BufReader`를 사용한 효율적인 읽기, 표준 입력(STDIN) 처리를 배웁니다.

## 3.1 cat의 작동 방식

### 기본 사용법

```bash
$ cat file.txt
This is the content of file.txt

$ cat file1.txt file2.txt
Content of file1
Content of file2
```

파일 이름을 주지 않거나 `-`를 주면 표준 입력에서 읽습니다:

```bash
$ echo "Hello" | cat
Hello

$ cat -
Type something here (Ctrl+D to end)
Type something here (Ctrl+D to end)
```

### 주요 옵션

| 옵션 | 설명 |
|------|------|
| `-n` | 모든 줄에 번호 출력 |
| `-b` | 비어있지 않은 줄에만 번호 출력 |
| `-s` | 연속된 빈 줄을 하나로 압축 |
| `-A` | 특수 문자 표시 |
| `-E` | 줄 끝에 $ 표시 |
| `-T` | 탭을 ^I로 표시 |

### 줄 번호 출력 예시

```bash
$ cat -n file.txt
     1	Line 1
     2	Line 2
     3
     4	Line 4

$ cat -b file.txt
     1	Line 1
     2	Line 2

     3	Line 4
```

`-n`은 모든 줄에, `-b`는 비어있지 않은 줄에만 번호를 붙입니다.

### 존재하지 않는 파일 처리

```bash
$ cat nonexistent.txt
cat: nonexistent.txt: No such file or directory

$ echo $?
1
```

`cat`은 파일을 찾을 수 없으면 에러 메시지를 출력하고 종료 코드 1을 반환합니다.

### 여러 파일 처리

```bash
$ cat file1.txt nonexistent.txt file2.txt
Content of file1
cat: nonexistent.txt: No such file or directory
Content of file2

$ echo $?
1
```

흥미롭게도, 중간에 존재하지 않는 파일이 있어도 나머지 파일은 계속 처리합니다. 하지만 종료 코드는 1입니다.

---

## 3.2 시작하기

새 프로젝트를 만듭니다:

```bash
$ cd ~/Rust-Book/projects
$ cargo new ch03-catr
$ cd ch03-catr
```

---

## 3.2.1 테스트로 시작하기

TDD(Test-Driven Development) 방식으로 진행합니다. 먼저 테스트 환경을 구성합니다.

### 의존성 추가

`Cargo.toml`:

```toml
[package]
name = "ch03-catr"
version = "0.1.0"
edition = "2021"

[dependencies]
clap = { version = "4", features = ["derive"] }

[dev-dependencies]
assert_cmd = "2"
predicates = "3"
rand = "0.8"
```

### 테스트 입력 파일 생성

```bash
$ mkdir -p tests/inputs
```

테스트에 사용할 파일들을 만듭니다:

`tests/inputs/empty.txt`: (빈 파일)

`tests/inputs/fox.txt`:
```
The quick brown fox jumps over the lazy dog.
```

`tests/inputs/spiders.txt`:
```
Don't worry, spiders,
I keep house
casually.
```

`tests/inputs/the-bustle.txt`:
```
The bustle in a house
The morning after death
Is solemnest of industries
Enacted upon earth,—

The sweeping up the heart,
And putting love away
We shall not want to use again
Until eternity.
```

---

## 3.2.2 매개변수 정의하기

`src/main.rs`:

```rust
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
            Ok(_) => println!("Opened {}", filename),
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

코드를 분석해 봅시다:

### MyResult 타입

```rust
type MyResult<T> = Result<T, Box<dyn Error>>;
```

제네릭 타입 별칭입니다. `T`는 성공 시 반환할 타입을 나타냅니다.

### conflicts_with 속성

```rust
#[arg(short = 'n', long = "number", conflicts_with = "number_nonblank")]
number_lines: bool,
```

`-n`과 `-b`는 함께 사용할 수 없습니다. `conflicts_with`를 사용하면 clap이 이를 자동으로 검증합니다.

```bash
$ cargo run -- -n -b file.txt
error: the argument '--number' cannot be used with '--number-nonblank'
```

### Box<dyn BufRead>

```rust
fn open(filename: &str) -> MyResult<Box<dyn BufRead>>
```

`BufRead`는 버퍼링된 읽기를 위한 트레이트입니다. `Box<dyn BufRead>`는 `BufRead`를 구현하는 임의의 타입을 힙에 할당해서 반환합니다.

왜 `Box<dyn BufRead>`를 사용할까요? `open` 함수는 파일이나 stdin 둘 중 하나를 반환해야 합니다:

- 파일: `BufReader<File>`
- stdin: `BufReader<Stdin>`

두 타입이 다르기 때문에, 공통 트레이트인 `BufRead`를 사용하고 `Box`로 감싸서 동적 디스패치를 합니다.

### match와 패턴 매칭

```rust
match filename {
    "-" => Ok(Box::new(BufReader::new(io::stdin()))),
    _ => Ok(Box::new(BufReader::new(File::open(filename)?))),
}
```

`match`는 러스트의 패턴 매칭 구문입니다:
- `"-"`: 문자열 리터럴과 일치
- `_`: 나머지 모든 경우 (와일드카드)

---

## 3.2.3 파일 인수 반복 처리하기

테스트를 위해 현재 코드를 실행해 봅시다:

```bash
$ cargo run -- tests/inputs/fox.txt
Opened tests/inputs/fox.txt

$ cargo run -- tests/inputs/fox.txt tests/inputs/spiders.txt
Opened tests/inputs/fox.txt
Opened tests/inputs/spiders.txt

$ cargo run -- tests/inputs/nonexistent.txt
Failed to open tests/inputs/nonexistent.txt: No such file or directory (os error 2)
```

잘 동작합니다. 이제 실제로 파일 내용을 출력하도록 수정합니다.

---

## 3.2.4 파일 또는 STDIN 열기

파일 내용을 읽어서 출력하도록 `run` 함수를 수정합니다:

```rust
fn run(args: Args) -> MyResult<()> {
    for filename in &args.files {
        match open(filename) {
            Err(e) => eprintln!("Failed to open {}: {}", filename, e),
            Ok(reader) => {
                for line_result in reader.lines() {
                    let line = line_result?;
                    println!("{}", line);
                }
            }
        }
    }
    Ok(())
}
```

### BufRead::lines()

`lines()` 메서드는 각 줄을 `Result<String, io::Error>`로 반환하는 이터레이터를 생성합니다.

```rust
for line_result in reader.lines() {
    let line = line_result?;  // 에러 처리
    println!("{}", line);
}
```

`lines()`는 줄 끝의 개행 문자를 제거합니다. 따라서 `println!`으로 다시 개행을 추가합니다.

### 테스트

```bash
$ cargo run -- tests/inputs/fox.txt
The quick brown fox jumps over the lazy dog.

$ echo "Hello from stdin" | cargo run
Hello from stdin
```

---

## 3.2.5 테스트 스위트 사용하기

`tests/cli.rs`:

```rust
use assert_cmd::Command;
use predicates::prelude::*;
use rand::{distributions::Alphanumeric, Rng};
use std::fs;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PRG: &str = "ch03-catr";
const EMPTY: &str = "tests/inputs/empty.txt";
const FOX: &str = "tests/inputs/fox.txt";
const SPIDERS: &str = "tests/inputs/spiders.txt";
const BUSTLE: &str = "tests/inputs/the-bustle.txt";

// 랜덤 문자열 생성 (존재하지 않는 파일명 테스트용)
fn gen_bad_file() -> String {
    loop {
        let filename: String = rand::thread_rng()
            .sample_iter(&Alphanumeric)
            .take(7)
            .map(char::from)
            .collect();

        if fs::metadata(&filename).is_err() {
            return filename;
        }
    }
}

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
fn skips_bad_file() -> TestResult {
    let bad = gen_bad_file();
    let expected = format!("Failed to open {}: ", bad);
    Command::cargo_bin(PRG)?
        .arg(&bad)
        .assert()
        .success()
        .stderr(predicate::str::contains(expected));
    Ok(())
}

fn run(args: &[&str], expected_file: &str) -> TestResult {
    let expected = fs::read_to_string(expected_file)?;
    Command::cargo_bin(PRG)?
        .args(args)
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn empty() -> TestResult {
    run(&[EMPTY], "tests/expected/empty.txt.out")
}

#[test]
fn empty_n() -> TestResult {
    run(&["-n", EMPTY], "tests/expected/empty.txt.n.out")
}

#[test]
fn empty_b() -> TestResult {
    run(&["-b", EMPTY], "tests/expected/empty.txt.b.out")
}

#[test]
fn fox() -> TestResult {
    run(&[FOX], "tests/expected/fox.txt.out")
}

#[test]
fn fox_n() -> TestResult {
    run(&["-n", FOX], "tests/expected/fox.txt.n.out")
}

#[test]
fn fox_b() -> TestResult {
    run(&["-b", FOX], "tests/expected/fox.txt.b.out")
}

#[test]
fn spiders() -> TestResult {
    run(&[SPIDERS], "tests/expected/spiders.txt.out")
}

#[test]
fn spiders_n() -> TestResult {
    run(&["-n", SPIDERS], "tests/expected/spiders.txt.n.out")
}

#[test]
fn spiders_b() -> TestResult {
    run(&["-b", SPIDERS], "tests/expected/spiders.txt.b.out")
}

#[test]
fn bustle() -> TestResult {
    run(&[BUSTLE], "tests/expected/the-bustle.txt.out")
}

#[test]
fn bustle_n() -> TestResult {
    run(&["-n", BUSTLE], "tests/expected/the-bustle.txt.n.out")
}

#[test]
fn bustle_b() -> TestResult {
    run(&["-b", BUSTLE], "tests/expected/the-bustle.txt.b.out")
}

#[test]
fn all() -> TestResult {
    run(&[FOX, SPIDERS, BUSTLE], "tests/expected/all.out")
}

#[test]
fn all_n() -> TestResult {
    run(&["-n", FOX, SPIDERS, BUSTLE], "tests/expected/all.n.out")
}

#[test]
fn all_b() -> TestResult {
    run(&["-b", FOX, SPIDERS, BUSTLE], "tests/expected/all.b.out")
}
```

### 예상 출력 파일 생성

실제 `cat` 명령의 출력을 파일로 저장합니다:

```bash
mkdir -p tests/expected

# 빈 파일
cat tests/inputs/empty.txt > tests/expected/empty.txt.out
cat -n tests/inputs/empty.txt > tests/expected/empty.txt.n.out
cat -b tests/inputs/empty.txt > tests/expected/empty.txt.b.out

# fox.txt
cat tests/inputs/fox.txt > tests/expected/fox.txt.out
cat -n tests/inputs/fox.txt > tests/expected/fox.txt.n.out
cat -b tests/inputs/fox.txt > tests/expected/fox.txt.b.out

# spiders.txt
cat tests/inputs/spiders.txt > tests/expected/spiders.txt.out
cat -n tests/inputs/spiders.txt > tests/expected/spiders.txt.n.out
cat -b tests/inputs/spiders.txt > tests/expected/spiders.txt.b.out

# the-bustle.txt
cat tests/inputs/the-bustle.txt > tests/expected/the-bustle.txt.out
cat -n tests/inputs/the-bustle.txt > tests/expected/the-bustle.txt.n.out
cat -b tests/inputs/the-bustle.txt > tests/expected/the-bustle.txt.b.out

# 모든 파일
cat tests/inputs/fox.txt tests/inputs/spiders.txt tests/inputs/the-bustle.txt > tests/expected/all.out
cat -n tests/inputs/fox.txt tests/inputs/spiders.txt tests/inputs/the-bustle.txt > tests/expected/all.n.out
cat -b tests/inputs/fox.txt tests/inputs/spiders.txt tests/inputs/the-bustle.txt > tests/expected/all.b.out
```

---

## 3.3 설루션

### 3.3.1 파일의 내용을 줄 단위로 읽기

기본 `cat` 기능은 이미 구현했습니다. 이제 줄 번호 기능을 추가합니다.

### 3.3.2 줄 번호 인쇄하기

완성된 `run` 함수:

```rust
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
```

### 형식 지정자

`{:6}`은 최소 6칸 너비로 오른쪽 정렬하여 출력합니다:

```rust
println!("{:6}", 1);    // "     1"
println!("{:6}", 100);  // "   100"
println!("{:<6}", 1);   // "1     " (왼쪽 정렬)
println!("{:06}", 1);   // "000001" (0으로 채우기)
```

### 완성된 main.rs

```rust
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
```

---

## 3.4 한 걸음 더 나아가기

### 과제 1: -s 옵션 구현

연속된 빈 줄을 하나로 압축하는 `-s` 옵션을 구현해 보세요:

```bash
$ cat -s file.txt
```

### 과제 2: -E 옵션 구현

각 줄 끝에 `$`를 표시하는 `-E` 옵션을 구현해 보세요:

```bash
$ cat -E file.txt
Line 1$
Line 2$
```

### 과제 3: -T 옵션 구현

탭 문자를 `^I`로 표시하는 `-T` 옵션을 구현해 보세요.

### 과제 4: 여러 파일에서 줄 번호 연속

현재 구현에서는 각 파일마다 줄 번호가 1부터 시작합니다. 여러 파일을 지정했을 때 줄 번호가 연속되도록 수정해 보세요.

힌트: `line_num`을 루프 바깥으로 옮깁니다.

---

## 요약

이번 장에서 배운 내용:

### 파일 I/O

- `File::open()`: 파일 열기
- `BufReader`: 버퍼링된 읽기
- `BufRead::lines()`: 줄 단위 이터레이터

### Result와 Option

- `?` 연산자로 에러 전파
- `match`로 Result 처리
- `Box<dyn Error>`로 다양한 에러 타입 처리

### 트레이트 객체

- `dyn Trait`: 동적 디스패치
- `Box<dyn BufRead>`: 힙에 할당된 트레이트 객체

### 다음 장 미리보기

다음 장에서는 `head` 명령을 구현합니다. 바이트와 문자의 차이, UTF-8 인코딩, `Take` 트레이트를 배웁니다.

---

[이전 장: Chapter 2 - 메아리 테스트: echo](02-echo.md)

[다음 장: Chapter 4 - 두통: head](04-head.md)
