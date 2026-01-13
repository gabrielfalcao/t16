use clap::{Parser, Subcommand};

use crate::generate;

#[derive(Parser, Debug)]
#[command(version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub commands: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    G(Generate),
    P(Parse),
}

#[derive(Parser, Debug)]
pub struct Generate {
    #[arg(short, long)]
    pub oneway: bool,

    #[arg(short, long)]
    pub nanoseconds: bool,
}

#[derive(Parser, Debug)]
pub struct Parse {
    #[arg()]
    pub parse_data: Vec<String>,

    #[arg(short, long)]
    pub oneway: bool,

    #[arg(short, long, help="output parsed date/time as unix timestamp. This is equivalent to passing --format=%s")]
    pub unix: bool,

    #[arg(short, long, conflicts_with_all=["unix"], help="output parsed date/time using standard strftime format")]
    pub format: Option<String>,

}

pub trait Dispatch: Parser {
    fn dispatch() {
        Self::parse().cli()
    }
    fn cli(&self);
}

impl Dispatch for Parse {
    fn cli(&self) {
        use crate::fun::parse;
        for item in self.parse_data.iter() {
            let data = parse(&item, self.oneway);
            let datetime = data.to_chrono();
            if let Some(fmt) = &self.format {
                let user_formatted = datetime.format(&fmt);
                println!("{}", user_formatted);
            } else if self.unix {
                println!("{}", &datetime.timestamp());
            } else {
                println!("{}", &datetime);
            }
        }
    }
}
impl Dispatch for Generate {
    fn cli(&self) {
        println!("{}", generate(self.nanoseconds, self.oneway));
    }
}
impl Dispatch for Cli {
    fn cli(&self) {
        match Cli::parse().commands {
            Commands::G(run) => run.cli(),
            Commands::P(run) => run.cli(),
        }
    }
}
