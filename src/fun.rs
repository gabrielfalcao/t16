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

use chrono::Utc;
use crate::Data;
use hex;
use crate::xp;

pub fn generate(nanoseconds: bool, oneway: bool) -> String {
    let now = Data::from_datetime(Utc::now());

    let output = if nanoseconds {
        now.with_nanosecs()
    } else {
        now.without_nanosecs()
    };

    if oneway {
        format!(
            "{}{}",
            hex::encode(&now.oneway(&output)),
            hex::encode(&output)
        )
    } else {
        format!("{}", hex::encode(&output))
    }
}

pub fn parse(parse_data: &str, oneway: bool) -> Data {
    let mut parse_data = hex::decode(&xp(parse_data)).unwrap();
    if oneway {
        for _ in [0..12] {
            parse_data.remove(0);
        }
    }
    Data::from_bytes(&parse_data)
}
