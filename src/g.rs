use clap::Parser;
use t16::generate;

#[derive(Parser, Debug)]
pub struct Cli {
    #[arg(short, long)]
    oneway: bool,

    #[arg(short, long)]
    nanoseconds: bool,
}

fn main() {
    let args = Cli::parse();
    println!("{}", generate(args.nanoseconds, args.oneway));
}
