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
    year: Option<i32>,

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
    let year = args.year.unwrap_or_else(|| today.year());
    let month = args.month.unwrap_or_else(|| today.month());

    if args.show_year {
        for m in 1..=12 {
            print_month(year, m, today)?;
            println!();
        }
    } else {
        print_month(year, month, today)?;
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
            print!("{:>2} ", day);
        } else {
            print!("{:>2} ", day);
        }
        if (weekday + day) % 7 == 0 {
            println!();
        }
    }
    if (weekday + days_in_month) % 7 != 0 {
        println!();
    }

    Ok(())
}

fn days_in_month(year: i32, month: u32) -> u32 {
    let next_month = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    };
    next_month.unwrap().pred_opt().unwrap().day()
}
