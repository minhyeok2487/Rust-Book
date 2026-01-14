# Chapter 4: 두통 - head

---

`head` 명령은 파일의 처음 몇 줄 또는 바이트를 출력합니다. 간단해 보이지만, 이 명령을 구현하면서 바이트와 문자의 차이, UTF-8 인코딩, 여러 파일 처리 방법을 배웁니다.

## 4.1 head의 작동 방식

### 기본 사용법

```bash
$ head file.txt            # 처음 10줄 출력 (기본값)
$ head -n 5 file.txt       # 처음 5줄 출력
$ head -c 20 file.txt      # 처음 20바이트 출력
```

### 주요 옵션

| 옵션 | 설명 |
|------|------|
| `-n NUM` | 처음 NUM줄 출력 |
| `-c NUM` | 처음 NUM바이트 출력 |
| `-q` | 여러 파일 처리 시 헤더 생략 |
| `-v` | 항상 헤더 출력 |

### 여러 파일 처리

여러 파일을 처리할 때는 각 파일 앞에 헤더가 출력됩니다:

```bash
$ head -n 2 file1.txt file2.txt
==> file1.txt <==
Line 1 of file1
Line 2 of file1

==> file2.txt <==
Line 1 of file2
Line 2 of file2
```

### 바이트 vs 문자

`-c` 옵션은 **바이트** 단위로 작동합니다. ASCII 문자는 1바이트이지만, 한글이나 이모지 같은 유니코드 문자는 여러 바이트를 차지합니다:

```bash
$ echo "안녕하세요" | head -c 3
# 깨진 문자가 출력될 수 있음
```

---

## 4.2 시작하기

```bash
$ cd ~/Rust-Book/projects
$ cargo new ch04-headr
$ cd ch04-headr
```

### 의존성

`Cargo.toml`:

```toml
[package]
name = "ch04-headr"
version = "0.1.0"
edition = "2021"

[dependencies]
clap = { version = "4", features = ["derive"] }

[dev-dependencies]
assert_cmd = "2"
predicates = "3"
rand = "0.8"
```

---

## 4.2.1 인수 정의하기

```rust
use clap::Parser;
use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read};

type MyResult<T> = Result<T, Box<dyn Error>>;

#[derive(Parser, Debug)]
#[command(author, version, about = "Rust version of head")]
struct Args {
    /// Input file(s)
    #[arg(default_value = "-")]
    files: Vec<String>,

    /// Number of lines
    #[arg(short = 'n', long, default_value = "10", conflicts_with = "bytes")]
    lines: usize,

    /// Number of bytes
    #[arg(short = 'c', long)]
    bytes: Option<usize>,
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}

fn run(args: Args) -> MyResult<()> {
    let num_files = args.files.len();

    for (file_num, filename) in args.files.iter().enumerate() {
        match open(filename) {
            Err(e) => eprintln!("{}: {}", filename, e),
            Ok(mut reader) => {
                // 여러 파일일 때 헤더 출력
                if num_files > 1 {
                    println!(
                        "{}==> {} <==",
                        if file_num > 0 { "\n" } else { "" },
                        filename
                    );
                }

                if let Some(num_bytes) = args.bytes {
                    // 바이트 모드
                    let mut buffer = vec![0; num_bytes];
                    let bytes_read = reader.read(&mut buffer)?;
                    print!("{}", String::from_utf8_lossy(&buffer[..bytes_read]));
                } else {
                    // 줄 모드
                    let mut line = String::new();
                    for _ in 0..args.lines {
                        let bytes = reader.read_line(&mut line)?;
                        if bytes == 0 {
                            break;
                        }
                        print!("{}", line);
                        line.clear();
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

### conflicts_with

```rust
#[arg(short = 'n', long, default_value = "10", conflicts_with = "bytes")]
lines: usize,
```

`-n`과 `-c`는 함께 사용할 수 없습니다. clap이 자동으로 검증합니다.

### Option<usize>

```rust
#[arg(short = 'c', long)]
bytes: Option<usize>,
```

`-c` 옵션은 선택적입니다. 주어지지 않으면 `None`, 주어지면 `Some(value)`가 됩니다.

---

## 4.2.2 입력 파일 처리하기

### 여러 파일 헤더

```rust
if num_files > 1 {
    println!(
        "{}==> {} <==",
        if file_num > 0 { "\n" } else { "" },
        filename
    );
}
```

- 첫 번째 파일 전에는 빈 줄 없음
- 두 번째 파일부터는 빈 줄 추가

### BufRead::read_line

```rust
let mut line = String::new();
for _ in 0..args.lines {
    let bytes = reader.read_line(&mut line)?;
    if bytes == 0 {
        break;  // EOF
    }
    print!("{}", line);
    line.clear();
}
```

`read_line`은 줄 끝의 개행 문자를 포함합니다. 따라서 `print!`를 사용합니다 (`println!`이 아님).

---

## 4.2.3 바이트 읽기 vs. 문자 읽기

### 바이트 단위 읽기

```rust
let mut buffer = vec![0; num_bytes];
let bytes_read = reader.read(&mut buffer)?;
print!("{}", String::from_utf8_lossy(&buffer[..bytes_read]));
```

- `vec![0; num_bytes]`: 지정된 크기의 버퍼 생성
- `reader.read(&mut buffer)`: 버퍼에 바이트 읽기
- `String::from_utf8_lossy`: 유효하지 않은 UTF-8을 대체 문자로 처리

### UTF-8 인코딩

UTF-8에서 문자는 1~4바이트를 차지합니다:

| 문자 종류 | 바이트 수 | 예시 |
|-----------|-----------|------|
| ASCII | 1 | `a`, `Z`, `!` |
| 라틴 확장 | 2 | `é`, `ñ` |
| 한글, 일본어 등 | 3 | `안`, `あ`, `中` |
| 이모지 | 4 | `😀`, `🎉` |

```rust
fn main() {
    let s = "안녕";
    println!("문자 수: {}", s.chars().count());  // 2
    println!("바이트 수: {}", s.len());          // 6
}
```

### 문자 단위 읽기 (선택적 구현)

실제 `head`는 바이트 단위로 동작하지만, 문자 단위로 읽고 싶다면:

```rust
use std::io::Read;

fn read_chars<R: Read>(reader: R, num_chars: usize) -> String {
    reader
        .bytes()
        .filter_map(|b| b.ok())
        .map(|b| b as char)
        .take(num_chars)
        .collect()
}
```

---

## 4.3 설루션

### 4.3.1 파일의 내용을 한 줄씩 읽기

```rust
fn run(args: Args) -> MyResult<()> {
    let num_files = args.files.len();

    for (file_num, filename) in args.files.iter().enumerate() {
        match open(filename) {
            Err(e) => eprintln!("{}: {}", filename, e),
            Ok(mut reader) => {
                if num_files > 1 {
                    println!(
                        "{}==> {} <==",
                        if file_num > 0 { "\n" } else { "" },
                        filename
                    );
                }

                if let Some(num_bytes) = args.bytes {
                    let mut buffer = vec![0; num_bytes];
                    let bytes_read = reader.read(&mut buffer)?;
                    print!("{}", String::from_utf8_lossy(&buffer[..bytes_read]));
                } else {
                    let mut line = String::new();
                    for _ in 0..args.lines {
                        let bytes = reader.read_line(&mut line)?;
                        if bytes == 0 {
                            break;
                        }
                        print!("{}", line);
                        line.clear();
                    }
                }
            }
        }
    }
    Ok(())
}
```

### 4.3.2 테스트

```bash
$ cargo run -- tests/inputs/ten.txt
Line 1
Line 2
...
Line 10

$ cargo run -- -n 3 tests/inputs/ten.txt
Line 1
Line 2
Line 3

$ cargo run -- -c 5 tests/inputs/ten.txt
Line
```

---

## 4.4 한 걸음 더 나아가기

### 과제 1: 음수 인수 지원

실제 `head`는 `-n -3`처럼 음수 인수를 지원합니다 (마지막 3줄 제외한 모든 줄):

```bash
$ head -n -3 file.txt  # 마지막 3줄 제외
```

### 과제 2: -q 옵션 구현

여러 파일 처리 시 헤더를 생략하는 `-q` 옵션을 구현하세요.

### 과제 3: 문자 단위 옵션

`-m` 옵션으로 문자 단위 처리를 구현해 보세요.

---

## 요약

### 바이트 vs 문자

- ASCII: 1문자 = 1바이트
- UTF-8: 1문자 = 1~4바이트
- `str.len()`: 바이트 수
- `str.chars().count()`: 문자 수

### 파일 읽기

- `BufRead::read_line`: 한 줄 읽기 (개행 포함)
- `Read::read`: 지정된 바이트 읽기
- `String::from_utf8_lossy`: 유효하지 않은 UTF-8 처리

### 다음 장 미리보기

다음 장에서는 `wc` 명령을 구현합니다. 줄, 단어, 바이트를 세고 형식화된 출력을 생성합니다.

---

[이전 장: Chapter 3 - 캣워크 위에서: cat](03-cat.md)

[다음 장: Chapter 5 - 어머니께 전할 말: wc](05-wc.md)
