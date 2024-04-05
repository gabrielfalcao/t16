use clap::{Args, Parser, Subcommand};
use t16::{generate, parse};

#[derive(Parser, Debug)]
#[command(version, about)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub befehl: Befehl,
}

#[derive(Args, Debug)]
pub(crate) struct Parse {
    parse_data: String,

    #[arg(short, long)]
    oneway: bool,
}

#[derive(Args, Debug)]
pub(crate) struct Generate {
    #[arg(short, long)]
    oneway: bool,

    #[arg(short, long)]
    nanoseconds: bool,
}

#[derive(Debug, Subcommand)]
pub(crate) enum Befehl {
    G(Generate),
    P(Parse),
}

fn main() {
    match Cli::parse().befehl {
        Befehl::G(Generate {
            nanoseconds,
            oneway,
        }) => {
            println!("{}", generate(nanoseconds, oneway));
        }
        Befehl::P(Parse { parse_data, oneway }) => {
            println!("{:#?}", parse(&parse_data, oneway).to_chrono());
        }
    }
}
