use crate::{xp, Data};
use chrono::TimeZone;

pub fn generate(nanoseconds: bool, oneway: bool) -> String {
    let now = Data::now();

    let output = if nanoseconds { now.with_nanosecs() } else { now.without_nanosecs() };

    if oneway {
        format!("{}{}", hex::encode(&now.oneway(&output)), hex::encode(&output))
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

#[test]
fn test_generate_and_parse() {
    let now = chrono::Utc::now();
    let tag: u8 = now.format("%d").to_string().parse().unwrap();
    let mnat: u8 = now.format("%m").to_string().parse().unwrap();
    let yhre: u16 = now.format("%Y").to_string().parse().unwrap();
    let stun: u8 = now.format("%H").to_string().parse().unwrap();
    let min: u8 = now.format("%M").to_string().parse().unwrap();
    let sec: u8 = now.format("%S").to_string().parse().unwrap();
    let nano: u32 = 0;

    let data = parse(&generate(false, false), false);
    assert_eq!(
        data,
        Data {
            tag,
            mnat,
            yhre,
            stun,
            min,
            sec,
            nano,
        }
    )
}
