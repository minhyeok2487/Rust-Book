# Chapter 13: 달력 - cal

---

`cal`은 달력을 출력하는 유틸리티입니다. 날짜 연산과 텍스트 포맷팅을 배웁니다.

## 13.1 cal의 작동 방식

```bash
$ cal
    January 2024
Su Mo Tu We Th Fr Sa
    1  2  3  4  5  6
 7  8  9 10 11 12 13
14 15 16 17 18 19 20
21 22 23 24 25 26 27
28 29 30 31

$ cal 2024       # 연간 달력
$ cal 3 2024     # 특정 월
$ cal -y         # 올해 전체
```

---

## 13.2 설루션

```rust
use chrono::{Datelike, Local, NaiveDate};
use clap::Parser;
use std::error::Error;

type MyResult<T> = Result<T, Box<dyn Error>>;

#[derive(Parser, Debug)]
#[command(author, version, about = "Rust version of cal")]
struct Args {
    /// Month (1-12)
    #[arg(short = 'm', long)]
    month: Option<u32>,

    /// Year
    #[arg(default_value_t = Local::now().year())]
    year: i32,

    /// Show whole year
    #[arg(short = 'y', long)]
    show_year: bool,
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}

fn run(args: Args) -> MyResult<()> {
    let today = Local::now().naive_local().date();

    if args.show_year || args.month.is_none() {
        for month in 1..=12 {
            print_month(args.year, month, today)?;
            println!();
        }
    } else if let Some(month) = args.month {
        print_month(args.year, month, today)?;
    }

    Ok(())
}

fn print_month(year: i32, month: u32, today: NaiveDate) -> MyResult<()> {
    let first = NaiveDate::from_ymd_opt(year, month, 1)
        .ok_or_else(|| format!("Invalid date: {}-{}", year, month))?;

    let month_name = first.format("%B %Y").to_string();
    println!("{:^20}", month_name);
    println!("Su Mo Tu We Th Fr Sa");

    let weekday = first.weekday().num_days_from_sunday();
    print!("{}", "   ".repeat(weekday as usize));

    let days_in_month = days_in_month(year, month);
    for day in 1..=days_in_month {
        let date = NaiveDate::from_ymd_opt(year, month, day).unwrap();
        if date == today {
            print!("{:>2} ", day);  // 오늘 강조 (실제로는 ANSI 코드 사용)
        } else {
            print!("{:>2} ", day);
        }
        if (weekday + day) % 7 == 0 {
            println!();
        }
    }
    println!();

    Ok(())
}

fn days_in_month(year: i32, month: u32) -> u32 {
    NaiveDate::from_ymd_opt(year, month + 1, 1)
        .unwrap_or_else(|| NaiveDate::from_ymd_opt(year + 1, 1, 1).unwrap())
        .pred_opt()
        .unwrap()
        .day()
}
```

---

## 요약

- **chrono 크레이트**: 날짜/시간 처리
- **NaiveDate**: 시간대 없는 날짜 타입
- **달력 계산**: 월의 첫 날 요일, 일수 계산

---

[이전 장: Chapter 12 - 행운의 쿠키: fortune](12-fortune.md)

[다음 장: Chapter 14 - 목록: ls](14-ls.md)
