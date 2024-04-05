use chrono::Utc;
use crate::data::Data;
use hex;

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
    let mut parse_data = hex::decode(&parse_data).unwrap();
    if oneway {
        for _ in [0..12] {
            parse_data.remove(0);
        }
    }
    Data::from_bytes(&parse_data)
}
