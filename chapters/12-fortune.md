# Chapter 12: 행운의 쿠키 - fortune

---

`fortune`은 랜덤하게 격언이나 명언을 출력하는 재미있는 유틸리티입니다. 랜덤 선택과 파일 파싱을 배웁니다.

## 12.1 fortune의 작동 방식

```bash
$ fortune
The best way to predict the future is to invent it.
    -- Alan Kay

$ fortune -s  # 짧은 것만
$ fortune -l  # 긴 것만
```

---

## 12.2 설루션

```rust
use clap::Parser;
use rand::prelude::*;
use std::error::Error;
use std::fs;
use std::path::PathBuf;

type MyResult<T> = Result<T, Box<dyn Error>>;

#[derive(Parser, Debug)]
#[command(author, version, about = "Rust version of fortune")]
struct Args {
    /// Fortune file or directory
    #[arg(default_value = "fortunes")]
    sources: Vec<PathBuf>,

    /// Random seed
    #[arg(short = 's', long)]
    seed: Option<u64>,
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}

fn run(args: Args) -> MyResult<()> {
    let fortunes = read_fortunes(&args.sources)?;
    if fortunes.is_empty() {
        return Err("No fortunes found".into());
    }

    let mut rng: Box<dyn RngCore> = match args.seed {
        Some(seed) => Box::new(StdRng::seed_from_u64(seed)),
        None => Box::new(thread_rng()),
    };

    let fortune = fortunes.choose(&mut *rng).unwrap();
    println!("{}", fortune);

    Ok(())
}

fn read_fortunes(sources: &[PathBuf]) -> MyResult<Vec<String>> {
    let mut fortunes = Vec::new();

    for source in sources {
        if source.is_file() {
            fortunes.extend(parse_fortune_file(source)?);
        } else if source.is_dir() {
            for entry in fs::read_dir(source)? {
                let entry = entry?;
                let path = entry.path();
                if path.is_file() && !path.to_string_lossy().ends_with(".dat") {
                    fortunes.extend(parse_fortune_file(&path)?);
                }
            }
        }
    }

    Ok(fortunes)
}

fn parse_fortune_file(path: &PathBuf) -> MyResult<Vec<String>> {
    let content = fs::read_to_string(path)?;
    Ok(content
        .split("\n%\n")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect())
}
```

---

## 요약

- **rand 크레이트**: 난수 생성, 시드 설정
- **파일 포맷 파싱**: `%` 구분자로 항목 분리
- **경로 처리**: 파일과 디렉터리 모두 지원

---

[이전 장: Chapter 11 - 꼬리: tail](11-tail.md)

[다음 장: Chapter 13 - 달력: cal](13-cal.md)
