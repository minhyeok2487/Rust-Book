# Chapter 2: 메아리 테스트 - echo

---

`echo`는 주어진 텍스트를 그대로 출력하는 간단한 명령입니다. 하지만 이 간단한 프로그램을 구현하면서 우리는 중요한 개념들을 배웁니다: 명령줄 인수 처리, `clap` 크레이트 사용법, derive 매크로, 그리고 테스트 출력 파일과의 비교입니다.

## 2.1 echo의 작동 방식

`echo` 명령은 인수로 받은 텍스트를 표준 출력으로 내보냅니다:

```bash
$ echo Hello, World!
Hello, World!

$ echo Hello    World
Hello World

$ echo "Hello    World"
Hello    World
```

### 기본 동작

여러 개의 인수를 주면 공백으로 연결하여 출력합니다:

```bash
$ echo one two three
one two three
```

인수가 없으면 빈 줄만 출력합니다:

```bash
$ echo

$
```

### 줄 바꿈 제어: -n 옵션

기본적으로 `echo`는 출력 끝에 줄 바꿈을 추가합니다. `-n` 옵션을 사용하면 줄 바꿈을 생략합니다:

```bash
$ echo -n Hello
Hello$
```

위에서 `$`는 쉘 프롬프트입니다. 줄 바꿈이 없어서 프롬프트가 바로 이어집니다.

이 옵션은 스크립트에서 사용자 입력을 받을 때 유용합니다:

```bash
echo -n "Enter your name: "
read name
echo "Hello, $name!"
```

### 이스케이프 시퀀스: -e 옵션

일부 버전의 `echo`는 `-e` 옵션으로 이스케이프 시퀀스를 해석합니다:

```bash
$ echo -e "Hello\tWorld"   # 탭
Hello	World

$ echo -e "Line1\nLine2"   # 줄 바꿈
Line1
Line2
```

> **참고**: macOS의 기본 `echo`와 GNU `echo`는 동작이 다릅니다. 이 책에서는 가장 기본적인 기능(-n 옵션)만 구현합니다.

### man 페이지 확인

```bash
$ man echo
```

또는 `--help` 옵션으로 도움말을 볼 수 있습니다:

```bash
$ echo --help
```

### BSD echo vs GNU echo

macOS는 BSD 계열이고, Linux는 보통 GNU coreutils를 사용합니다. 두 버전의 주요 차이점:

| 기능 | BSD echo | GNU echo |
|------|----------|----------|
| `-n` 옵션 | 지원 | 지원 |
| `-e` 옵션 | 미지원 | 지원 |
| `--help` | 문자열로 출력 | 도움말 표시 |
| `--version` | 문자열로 출력 | 버전 표시 |

이 책에서는 두 버전에서 공통으로 지원하는 `-n` 옵션만 구현합니다.

---

## 2.2 시작하기

새 프로젝트를 만들어 봅시다:

```bash
$ cd ~/Rust-Book/projects
$ cargo new ch02-echor
     Created binary (application) `ch02-echor` package
$ cd ch02-echor
```

프로젝트 구조:

```
ch02-echor/
├── Cargo.toml
└── src
    └── main.rs
```

---

## 2.2.1 명령줄 인수에 접근하기

러스트에서 명령줄 인수에 접근하는 방법을 알아봅시다.

### std::env::args 사용하기

표준 라이브러리의 `std::env::args` 함수는 명령줄 인수의 이터레이터를 반환합니다.

`src/main.rs`:

```rust
fn main() {
    let args: Vec<String> = std::env::args().collect();
    println!("{:?}", args);
}
```

실행해 봅시다:

```bash
$ cargo run
    Finished dev [unoptimized + debuginfo] target(s) in 0.01s
     Running `target/debug/ch02-echor`
["target/debug/ch02-echor"]

$ cargo run hello world
    Finished dev [unoptimized + debuginfo] target(s) in 0.01s
     Running `target/debug/ch02-echor hello world`
["target/debug/ch02-echor", "hello", "world"]

$ cargo run -- -n hello world
    Finished dev [unoptimized + debuginfo] target(s) in 0.01s
     Running `target/debug/ch02-echor -n hello world`
["target/debug/ch02-echor", "-n", "hello", "world"]
```

몇 가지 관찰:

1. 첫 번째 인수(`args[0]`)는 프로그램 경로입니다.
2. `cargo run` 뒤의 인수들은 프로그램에 전달됩니다.
3. `--`는 cargo와 프로그램 인수를 구분합니다. `-n`처럼 대시로 시작하는 인수를 전달할 때 유용합니다.

### 이터레이터란?

`std::env::args()`는 `Args` 타입을 반환합니다. 이것은 **이터레이터(iterator)**입니다.

이터레이터는 시퀀스의 요소들을 하나씩 순회할 수 있는 객체입니다. 러스트의 이터레이터는 **지연 평가(lazy evaluation)**됩니다. 즉, 요청할 때까지 값을 생성하지 않습니다.

```rust
fn main() {
    // args()는 이터레이터를 반환
    let args = std::env::args();

    // for 루프로 순회
    for arg in args {
        println!("{}", arg);
    }
}
```

이터레이터의 주요 메서드:

| 메서드 | 설명 |
|--------|------|
| `collect()` | 이터레이터를 컬렉션(Vec, HashMap 등)으로 변환 |
| `next()` | 다음 요소 반환 (Option<T>) |
| `skip(n)` | 처음 n개 요소 건너뛰기 |
| `take(n)` | 처음 n개 요소만 가져오기 |
| `filter(f)` | 조건에 맞는 요소만 필터링 |
| `map(f)` | 각 요소를 변환 |
| `enumerate()` | (인덱스, 값) 쌍으로 변환 |

### 인수 처리하기

프로그램 이름을 제외한 인수들만 가져오려면 `skip(1)`을 사용합니다:

```rust
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("Arguments: {:?}", args);
}
```

```bash
$ cargo run hello world
Arguments: ["hello", "world"]
```

### 기본적인 echo 구현

이제 기본적인 `echo`를 구현해 봅시다:

```rust
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("{}", args.join(" "));
}
```

```bash
$ cargo run Hello World
Hello World
```

`args.join(" ")`는 벡터의 요소들을 공백으로 연결한 문자열을 반환합니다.

### -n 옵션 처리하기

`-n` 옵션을 처리해 봅시다:

```rust
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    // 첫 번째 인수가 "-n"인지 확인
    let (no_newline, text_args) = if args.first() == Some(&String::from("-n")) {
        (true, &args[1..])
    } else {
        (false, &args[..])
    };

    // 텍스트 출력
    let text = text_args.join(" ");

    if no_newline {
        print!("{}", text);
    } else {
        println!("{}", text);
    }
}
```

```bash
$ cargo run Hello World
Hello World

$ cargo run -- -n Hello World
Hello World$
```

작동하지만, 코드가 복잡해지고 있습니다. 실제 프로그램에서는 명령줄 파싱 라이브러리를 사용하는 것이 좋습니다.

---

## 2.2.2 clap을 의존성으로 추가하기

**clap**은 러스트에서 가장 인기 있는 명령줄 인수 파싱 크레이트입니다. 이름은 **C**ommand **L**ine **A**rgument **P**arser의 약자입니다.

### clap 추가하기

```bash
$ cargo add clap --features derive
    Updating crates.io index
      Adding clap v4.x.x to dependencies
             Features: derive
```

또는 `Cargo.toml`을 직접 편집합니다:

```toml
[package]
name = "ch02-echor"
version = "0.1.0"
edition = "2021"

[dependencies]
clap = { version = "4", features = ["derive"] }

[dev-dependencies]
assert_cmd = "2"
predicates = "3"
```

### features란?

Cargo에서 **feature**는 크레이트의 선택적 기능을 활성화하는 방법입니다. clap의 `derive` feature를 활성화하면 파생(derive) 매크로를 사용할 수 있습니다.

```toml
# 여러 feature 활성화
clap = { version = "4", features = ["derive", "cargo"] }

# 기본 feature만 사용
clap = "4"
```

### clap의 두 가지 스타일

clap은 두 가지 방식으로 사용할 수 있습니다:

**1. Builder 스타일** (명시적, 절차적):

```rust
use clap::{Arg, Command};

fn main() {
    let matches = Command::new("echo")
        .version("0.1.0")
        .about("Rust version of echo")
        .arg(
            Arg::new("text")
                .help("Input text")
                .required(false)
                .num_args(0..)
        )
        .arg(
            Arg::new("omit_newline")
                .short('n')
                .help("Do not print newline")
                .action(clap::ArgAction::SetTrue)
        )
        .get_matches();

    let text: Vec<&str> = matches
        .get_many::<String>("text")
        .unwrap_or_default()
        .map(|s| s.as_str())
        .collect();

    let omit_newline = matches.get_flag("omit_newline");

    // ...
}
```

**2. Derive 스타일** (선언적, 매크로 기반):

```rust
use clap::Parser;

#[derive(Parser)]
#[command(version, about = "Rust version of echo")]
struct Args {
    /// Input text
    #[arg(required = false)]
    text: Vec<String>,

    /// Do not print newline
    #[arg(short = 'n')]
    omit_newline: bool,
}

fn main() {
    let args = Args::parse();
    // ...
}
```

Derive 스타일이 더 간결하고 읽기 쉬워서 이 책에서 주로 사용합니다.

---

## 2.2.3 clap으로 명령줄 인수 파싱하기

Derive 스타일로 `echo`를 구현해 봅시다.

### Args 구조체 정의

`src/main.rs`:

```rust
use clap::Parser;

/// Rust version of `echo`
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Input text
    #[arg(required = false)]
    text: Vec<String>,

    /// Do not print newline
    #[arg(short = 'n')]
    omit_newline: bool,
}

fn main() {
    let args = Args::parse();
    println!("{:?}", args);
}
```

코드를 분석해 봅시다:

- `#[derive(Parser, Debug)]`: `Parser` 트레이트와 `Debug` 트레이트를 자동으로 구현합니다.
- `#[command(...)]`: 프로그램 레벨 설정입니다.
- `/// 주석`: 문서 주석입니다. clap은 이를 도움말 메시지로 사용합니다.
- `#[arg(...)]`: 인수별 설정입니다.
- `text: Vec<String>`: 여러 개의 텍스트 인수를 받습니다.
- `omit_newline: bool`: `-n` 플래그입니다.

### 실행해 보기

```bash
$ cargo run -- --help
Rust version of `echo`

Usage: ch02-echor [OPTIONS] [TEXT]...

Arguments:
  [TEXT]...  Input text

Options:
  -n             Do not print newline
  -h, --help     Print help
  -V, --version  Print version

$ cargo run -- --version
ch02-echor 0.1.0

$ cargo run Hello World
Args { text: ["Hello", "World"], omit_newline: false }

$ cargo run -- -n Hello World
Args { text: ["Hello", "World"], omit_newline: true }
```

clap이 자동으로:
- `--help`, `-h` 옵션을 처리
- `--version`, `-V` 옵션을 처리
- 도움말 메시지를 생성
- 인수를 파싱하고 검증

### 파생(Derive) 매크로 이해하기

`#[derive(Parser)]`는 컴파일 시점에 `Args` 구조체에 대한 코드를 생성합니다. 이를 **절차적 매크로(procedural macro)** 또는 **파생 매크로(derive macro)**라고 합니다.

```rust
#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}
```

위 코드는 컴파일러가 `Debug`, `Clone`, `PartialEq` 트레이트의 구현을 자동으로 생성하게 합니다.

### 속성(Attribute) 이해하기

`#[...]`는 **속성(attribute)**입니다. 속성은 코드에 메타데이터를 추가합니다.

```rust
// 아이템에 적용
#[derive(Debug)]
struct MyStruct;

// 필드에 적용
struct Args {
    #[arg(short)]
    verbose: bool,
}

// 함수에 적용
#[test]
fn my_test() {}

// 조건부 컴파일
#[cfg(target_os = "linux")]
fn linux_only() {}
```

clap에서 사용하는 주요 속성:

| 속성 | 레벨 | 설명 |
|------|------|------|
| `#[command(...)]` | struct | 명령 설정 |
| `#[arg(...)]` | field | 인수 설정 |
| `short` | arg | 짧은 플래그 (-n) |
| `long` | arg | 긴 플래그 (--name) |
| `default_value` | arg | 기본값 |
| `required` | arg | 필수 여부 |
| `value_name` | arg | 값 이름 (도움말에 표시) |

### 인수 타입

clap은 필드 타입에 따라 인수의 동작을 결정합니다:

```rust
struct Args {
    // 불리언 플래그 (값 없음)
    #[arg(short)]
    verbose: bool,

    // 필수 문자열 인수
    name: String,

    // 선택적 문자열 인수
    #[arg(short)]
    output: Option<String>,

    // 여러 값을 받는 인수
    files: Vec<String>,

    // 숫자 인수 (자동 파싱)
    #[arg(short, default_value_t = 10)]
    count: usize,
}
```

---

## 2.2.4 프로그램 출력 생성하기

이제 실제 echo 기능을 구현합니다.

### 완성된 코드

`src/main.rs`:

```rust
use clap::Parser;

/// Rust version of `echo`
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Input text
    text: Vec<String>,

    /// Do not print newline
    #[arg(short = 'n')]
    omit_newline: bool,
}

fn main() {
    let args = Args::parse();

    // 텍스트를 공백으로 연결
    let text = args.text.join(" ");

    // 줄 바꿈 여부에 따라 출력
    if args.omit_newline {
        print!("{}", text);
    } else {
        println!("{}", text);
    }
}
```

### 테스트

```bash
$ cargo run Hello World
Hello World

$ cargo run -- -n Hello World
Hello World$

$ cargo run
    # (빈 줄 출력)

$ cargo run -- -n
    # (아무것도 출력 안 함)
```

### print! vs println!

- `print!`: 줄 바꿈 없이 출력
- `println!`: 줄 바꿈과 함께 출력

둘 다 매크로이며, 포맷 문자열을 지원합니다:

```rust
let name = "Alice";
let age = 30;

println!("Name: {}", name);                    // Name: Alice
println!("Name: {name}");                      // Name: Alice (Rust 1.58+)
println!("Name: {}, Age: {}", name, age);      // Name: Alice, Age: 30
println!("{:?}", vec![1, 2, 3]);               // [1, 2, 3] (Debug 형식)
println!("{:#?}", vec![1, 2, 3]);              // 예쁜 Debug 형식
```

### 표준 출력 버퍼링

`print!`를 사용할 때 주의할 점이 있습니다. 표준 출력은 **라인 버퍼링(line buffered)**됩니다. 즉, 줄 바꿈이 있을 때까지 출력이 버퍼에 쌓입니다.

`print!`만 사용하면 프로그램이 종료될 때까지 출력이 안 보일 수 있습니다:

```rust
use std::io::{self, Write};
use std::thread;
use std::time::Duration;

fn main() {
    print!("Loading");
    for _ in 0..3 {
        thread::sleep(Duration::from_secs(1));
        print!(".");
        io::stdout().flush().unwrap();  // 버퍼 강제 출력
    }
    println!(" Done!");
}
```

우리의 `echo` 프로그램에서는 프로그램이 바로 종료되므로 이 문제가 발생하지 않습니다.

---

## 2.3 통합 테스트 작성하기

실제 `echo` 명령과 비교하여 우리 프로그램이 올바르게 동작하는지 테스트합니다.

### 테스트 전략

1. 실제 `echo` 명령의 출력을 파일로 저장
2. 우리 프로그램의 출력과 비교

### 테스트 디렉터리 구조

```
ch02-echor/
├── Cargo.toml
├── src/
│   └── main.rs
└── tests/
    ├── cli.rs          # 테스트 코드
    └── expected/       # 예상 출력 파일
        ├── hello1.txt
        ├── hello1.n.txt
        ├── hello2.txt
        └── hello2.n.txt
```

---

## 2.3.1 테스트 출력 파일 생성하기

실제 `echo` 명령의 출력을 파일로 저장합니다.

```bash
$ mkdir -p tests/expected

# 기본 출력
$ echo "Hello there" > tests/expected/hello1.txt

# -n 옵션
$ echo -n "Hello there" > tests/expected/hello1.n.txt

# 여러 인수
$ echo "Hello" "there" > tests/expected/hello2.txt

# 여러 인수 + -n
$ echo -n "Hello" "there" > tests/expected/hello2.n.txt
```

파일 내용 확인:

```bash
$ cat tests/expected/hello1.txt
Hello there

$ cat -A tests/expected/hello1.txt     # 특수 문자 표시
Hello there$                           # $는 줄 끝(LF)

$ cat -A tests/expected/hello1.n.txt
Hello there                            # 줄 바꿈 없음
```

> **참고**: Windows에서는 줄 끝이 CRLF(`\r\n`)일 수 있습니다. 테스트 파일은 Unix 형식(LF)으로 저장하세요.

---

## 2.3.2 프로그램 출력 비교하기

이제 테스트 코드를 작성합니다.

`tests/cli.rs`:

```rust
use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn dies_no_args() -> TestResult {
    // 인수 없이 실행하면 에러? 아니요, echo는 빈 줄을 출력합니다.
    // 이 테스트는 그냥 성공을 확인합니다.
    let mut cmd = Command::cargo_bin("ch02-echor")?;
    cmd.assert().success();
    Ok(())
}

#[test]
fn runs() -> TestResult {
    let mut cmd = Command::cargo_bin("ch02-echor")?;
    cmd.arg("hello").assert().success();
    Ok(())
}

#[test]
fn hello1() -> TestResult {
    let expected = fs::read_to_string("tests/expected/hello1.txt")?;
    let mut cmd = Command::cargo_bin("ch02-echor")?;
    cmd.arg("Hello there")
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn hello1_no_newline() -> TestResult {
    let expected = fs::read_to_string("tests/expected/hello1.n.txt")?;
    let mut cmd = Command::cargo_bin("ch02-echor")?;
    cmd.args(&["-n", "Hello there"])
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn hello2() -> TestResult {
    let expected = fs::read_to_string("tests/expected/hello2.txt")?;
    let mut cmd = Command::cargo_bin("ch02-echor")?;
    cmd.args(&["Hello", "there"])
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn hello2_no_newline() -> TestResult {
    let expected = fs::read_to_string("tests/expected/hello2.n.txt")?;
    let mut cmd = Command::cargo_bin("ch02-echor")?;
    cmd.args(&["-n", "Hello", "there"])
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}
```

### 테스트 실행

```bash
$ cargo test
   Compiling ch02-echor v0.1.0
    Finished test [unoptimized + debuginfo] target(s) in 2.50s
     Running tests/cli.rs

running 6 tests
test dies_no_args ... ok
test hello1 ... ok
test hello1_no_newline ... ok
test hello2 ... ok
test hello2_no_newline ... ok
test runs ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

---

## 2.3.3 Result 타입 사용하기

위 테스트에서 `TestResult` 타입을 사용했습니다:

```rust
type TestResult = Result<(), Box<dyn std::error::Error>>;
```

이것을 분석해 봅시다.

### 타입 별칭 (Type Alias)

`type` 키워드로 기존 타입에 새 이름을 붙일 수 있습니다:

```rust
type Meters = f64;
type Kilometers = f64;

fn distance(m: Meters) -> Kilometers {
    m / 1000.0
}
```

복잡한 타입에 특히 유용합니다:

```rust
// 복잡한 타입
type Callback = fn(i32, i32) -> i32;
type ParseResult<T> = Result<T, std::num::ParseIntError>;
```

### Box<dyn Error>

`Box<dyn std::error::Error>`는 "힙에 할당된 임의의 에러 타입"을 의미합니다.

- `Box<T>`: 힙에 할당된 값의 포인터
- `dyn Trait`: 동적 디스패치를 사용하는 트레이트 객체
- `std::error::Error`: 표준 에러 트레이트

이 타입은 다양한 에러 타입을 하나로 처리할 때 유용합니다:

```rust
use std::error::Error;
use std::fs::File;
use std::io::Read;

fn read_file(path: &str) -> Result<String, Box<dyn Error>> {
    let mut file = File::open(path)?;  // io::Error 가능
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;  // io::Error 가능
    Ok(contents)
}
```

### ? 연산자

`?` 연산자는 `Result`를 처리하는 편리한 방법입니다:

```rust
// ? 없이
fn read_file(path: &str) -> Result<String, std::io::Error> {
    let file = match File::open(path) {
        Ok(f) => f,
        Err(e) => return Err(e),
    };
    // ...
}

// ? 사용
fn read_file(path: &str) -> Result<String, std::io::Error> {
    let mut file = File::open(path)?;  // Err면 즉시 반환
    // ...
}
```

`?`는 다음과 같이 동작합니다:
1. `Ok(value)` → `value`를 추출하여 계속 진행
2. `Err(e)` → 현재 함수에서 `Err(e)`를 반환

### 테스트에서 Result 반환

테스트 함수가 `Result`를 반환하면, 에러 발생 시 자동으로 테스트가 실패합니다:

```rust
#[test]
fn my_test() -> Result<(), Box<dyn Error>> {
    let content = fs::read_to_string("test.txt")?;  // 파일 없으면 실패
    assert_eq!(content, "expected");
    Ok(())
}
```

이렇게 하면 `unwrap()`을 쓰지 않아도 되어 코드가 깔끔해집니다.

---

## 2.4 clap 파생 사용하기

clap의 파생 매크로를 더 자세히 살펴봅시다.

### 인수 순서

clap derive에서 인수의 순서는 구조체 필드 순서와 다를 수 있습니다. 위치 인수(positional arguments)는 필드 정의 순서대로, 옵션 인수는 별도로 처리됩니다.

```rust
#[derive(Parser)]
struct Args {
    /// Output file
    #[arg(short, long)]
    output: Option<String>,

    /// Input files (positional)
    files: Vec<String>,

    /// Verbose mode
    #[arg(short, long)]
    verbose: bool,
}
```

명령줄에서:
```bash
$ program -o out.txt file1.txt file2.txt -v
```

### 기본값

```rust
#[derive(Parser)]
struct Args {
    /// Number of lines
    #[arg(short = 'n', long, default_value_t = 10)]
    lines: usize,

    /// Separator
    #[arg(short, long, default_value = ",")]
    separator: String,
}
```

### 값 제한

```rust
use clap::{Parser, ValueEnum};

#[derive(ValueEnum, Clone, Debug)]
enum Format {
    Json,
    Csv,
    Text,
}

#[derive(Parser)]
struct Args {
    /// Output format
    #[arg(short, long, value_enum, default_value_t = Format::Text)]
    format: Format,

    /// Count (1-100)
    #[arg(short, long, value_parser = clap::value_parser!(u8).range(1..=100))]
    count: u8,
}
```

### 도움말 커스터마이징

```rust
/// My awesome program
///
/// This is a longer description that appears in --help.
/// It can span multiple lines.
#[derive(Parser)]
#[command(
    name = "myapp",
    author = "Your Name <email@example.com>",
    version = "1.0",
    about = "Short description",
    long_about = "Longer description for --help",
    after_help = "Examples:\n  myapp file.txt\n  myapp -n 10 file.txt"
)]
struct Args {
    /// Input file to process
    #[arg(value_name = "FILE", help = "The input file")]
    input: String,
}
```

### 서브커맨드

git처럼 서브커맨드를 가진 프로그램:

```rust
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "git")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Clone a repository
    Clone {
        /// Repository URL
        url: String,
    },
    /// Show commit history
    Log {
        /// Number of commits
        #[arg(short = 'n', default_value_t = 10)]
        count: usize,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Clone { url } => {
            println!("Cloning {}", url);
        }
        Commands::Log { count } => {
            println!("Showing {} commits", count);
        }
    }
}
```

---

## 요약

이번 장에서 배운 내용:

### echo 명령

- 인수를 공백으로 연결하여 출력
- `-n` 옵션으로 줄 바꿈 생략

### 명령줄 인수

- `std::env::args()`로 인수 접근
- 이터레이터 메서드 (`skip`, `collect` 등)

### clap 크레이트

| 기능 | 설명 |
|------|------|
| `#[derive(Parser)]` | 인수 파싱 자동 생성 |
| `#[command(...)]` | 프로그램 설정 |
| `#[arg(...)]` | 인수 설정 |
| `short`, `long` | 짧은/긴 플래그 |
| `default_value` | 기본값 |
| `value_enum` | 열거형 값 |

### 테스트

- 예상 출력 파일과 비교
- `type TestResult = Result<(), Box<dyn Error>>`
- `?` 연산자로 에러 전파

### 다음 장 미리보기

다음 장에서는 `cat` 명령을 구현합니다. 파일 읽기, `BufReader`, `Result`와 `Option` 타입을 더 깊이 다룹니다.

---

## 한 걸음 더 나아가기

### 과제 1: -e 옵션 구현

이스케이프 시퀀스를 해석하는 `-e` 옵션을 구현해 보세요:

```bash
$ echor -e "Hello\tWorld\nNew line"
Hello	World
New line
```

힌트: 문자열의 `replace` 메서드나 수동 파싱을 사용하세요.

### 과제 2: 여러 옵션 조합

`-n`과 `-e`를 동시에 사용할 수 있게 하세요:

```bash
$ echor -ne "Hello\tWorld"
Hello	World$
```

### 과제 3: stdin에서 읽기

인수가 없을 때 stdin에서 읽어서 출력하는 모드를 추가해 보세요:

```bash
$ echo "Hello from stdin" | echor
Hello from stdin
```

힌트: `std::io::stdin()`을 사용하세요.

### 과제 4: 색상 출력

`colored` 크레이트를 사용해서 색상 출력을 지원해 보세요:

```bash
$ echor --color red "Error message"
```

### 과제 5: 반복 출력

`-r` 옵션으로 텍스트를 여러 번 출력하는 기능을 추가해 보세요:

```bash
$ echor -r 3 "Hello"
Hello
Hello
Hello
```

---

## 연습 문제 해답

### 과제 1 해답

```rust
use clap::Parser;

#[derive(Parser)]
struct Args {
    text: Vec<String>,

    #[arg(short = 'n')]
    omit_newline: bool,

    #[arg(short = 'e')]
    interpret_escapes: bool,
}

fn main() {
    let args = Args::parse();
    let mut text = args.text.join(" ");

    if args.interpret_escapes {
        text = text
            .replace("\\n", "\n")
            .replace("\\t", "\t")
            .replace("\\r", "\r")
            .replace("\\\\", "\\");
    }

    if args.omit_newline {
        print!("{}", text);
    } else {
        println!("{}", text);
    }
}
```

### 과제 3 해답

```rust
use clap::Parser;
use std::io::{self, BufRead};

#[derive(Parser)]
struct Args {
    text: Vec<String>,

    #[arg(short = 'n')]
    omit_newline: bool,
}

fn main() {
    let args = Args::parse();

    let text = if args.text.is_empty() {
        // stdin에서 읽기
        let stdin = io::stdin();
        let mut lines = Vec::new();
        for line in stdin.lock().lines() {
            lines.push(line.unwrap());
        }
        lines.join("\n")
    } else {
        args.text.join(" ")
    };

    if args.omit_newline {
        print!("{}", text);
    } else {
        println!("{}", text);
    }
}
```

---

[이전 장: Chapter 1 - 위험한 진실: true/false](01-true-false.md)

[다음 장: Chapter 3 - 캣워크 위에서: cat](03-cat.md)
