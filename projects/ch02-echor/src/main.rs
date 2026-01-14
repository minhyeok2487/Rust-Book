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
