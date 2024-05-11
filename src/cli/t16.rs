//     .....
//  .H8888888h.  ~-.        oe        .ue~~%u.
//  888888888888x  `>     .@88      .d88   z88i
// X~     `?888888hx~ ==*88888     x888E  *8888
// '      x8.^"*88*"     88888    :8888E   ^""
//  `-:- X8888x          88888    98888E.=tWc.
//       488888>         88888    98888N  '888N
//     .. `"88*          88888    98888E   8888E
//   x88888nX"      .    88888    '8888E   8888E
//  !"*8888888n..  :     88888     ?888E   8888"
// '    "*88888888*      88888      "88&   888"
//         ^"***"`    '**%%%%%%**     ""==*""

use clap::{Parser, Subcommand};
use t16::{generate, parse};
use t16::{Generate, Parse};

#[derive(Parser, Debug)]
#[command(version, about)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub befehl: Befehl,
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
