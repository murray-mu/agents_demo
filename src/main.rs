use agents_demo::parser::parse_message;
use agents_demo::report::format_parse_result;

fn main() {
    let mut args = std::env::args();
    let program = args.next().unwrap_or_else(|| String::from("agents_demo"));

    let Some(input) = args.next() else {
        print_usage(&program);
        std::process::exit(1);
    };

    let output = format_parse_result(&input, parse_message(&input));
    println!("{output}");
}

fn print_usage(program: &str) {
    eprintln!("usage: {program} SYMBOL|SIDE|QTY|PRICE");
    eprintln!("example: {program} IBM|BUY|100|145250");
}
