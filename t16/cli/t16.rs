use clap::Parser;
use t16::{Cli, Dispatch};

fn main() {
    <Cli as Parser>::parse().cli()
}
