# Chapter 11: 꼬리 - tail

---

`tail`은 파일의 마지막 부분을 출력하는 유틸리티입니다. 역방향 파일 읽기와 seek 연산을 배웁니다.

## 11.1 tail의 작동 방식

### 기본 사용법

```bash
# 마지막 10줄 (기본값)
$ tail file.txt

# 마지막 5줄
$ tail -n 5 file.txt

# 마지막 100바이트
$ tail -c 100 file.txt

# 실시간 모니터링
$ tail -f log.txt
```

### 주요 옵션

| 옵션 | 설명 |
|------|------|
| `-n NUM` | 마지막 NUM줄 출력 |
| `-c NUM` | 마지막 NUM바이트 출력 |
| `-f` | 파일이 커지면 새 내용 출력 |
| `+NUM` | 처음부터 NUM번째 줄/바이트부터 출력 |

---

## 11.2 설루션

```rust
use clap::Parser;
use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom};

type MyResult<T> = Result<T, Box<dyn Error>>;

#[derive(Parser, Debug)]
#[command(author, version, about = "Rust version of tail")]
struct Args {
    /// Input file(s)
    #[arg(default_value = "-")]
    files: Vec<String>,

    /// Number of lines
    #[arg(short = 'n', long, default_value = "10", conflicts_with = "bytes")]
    lines: String,

    /// Number of bytes
    #[arg(short = 'c', long)]
    bytes: Option<String>,
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}

fn run(args: Args) -> MyResult<()> {
    for filename in &args.files {
        match File::open(filename) {
            Err(e) => eprintln!("{}: {}", filename, e),
            Ok(file) => {
                if let Some(ref bytes_str) = args.bytes {
                    let num_bytes = parse_num(bytes_str)?;
                    print_last_bytes(&file, num_bytes)?;
                } else {
                    let num_lines = parse_num(&args.lines)?;
                    print_last_lines(&file, num_lines)?;
                }
            }
        }
    }
    Ok(())
}

fn parse_num(val: &str) -> MyResult<i64> {
    val.parse::<i64>().map_err(|_| format!("Invalid number: {}", val).into())
}

fn print_last_lines(file: &File, num: i64) -> MyResult<()> {
    let reader = BufReader::new(file);
    let lines: Vec<String> = reader.lines().filter_map(|l| l.ok()).collect();
    let start = if num >= 0 {
        lines.len().saturating_sub(num as usize)
    } else {
        ((-num) as usize).min(lines.len())
    };
    for line in &lines[start..] {
        println!("{}", line);
    }
    Ok(())
}

fn print_last_bytes(file: &File, num: i64) -> MyResult<()> {
    let mut file = file.try_clone()?;
    let file_len = file.metadata()?.len() as i64;
    let start = if num >= 0 {
        (file_len - num).max(0) as u64
    } else {
        (-num).min(file_len) as u64
    };
    file.seek(SeekFrom::Start(start))?;
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer)?;
    print!("{}", String::from_utf8_lossy(&buffer));
    Ok(())
}
```

---

## 요약

- **Seek**: 파일 내 위치 이동
- **SeekFrom**: 시작/현재/끝 기준 오프셋 지정
- **역방향 읽기**: 전체 읽기 후 끝에서 잘라내기

---

[이전 장: Chapter 10 - 공통분모: comm](10-comm.md)

[다음 장: Chapter 12 - 행운의 쿠키: fortune](12-fortune.md)
