
use clap::Parser;
use t16::parse;

#[derive(Parser, Debug)]
pub struct Cli {
    #[arg()]
    parse_data: String,

    #[arg(short, long)]
    oneway: bool,
}

fn main() {
    let args = Cli::parse();
    println!("{}", parse(&args.parse_data, args.oneway));
}
