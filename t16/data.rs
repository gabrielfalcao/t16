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

use chrono::{DateTime, NaiveDate, NaiveDateTime, NaiveTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, PartialOrd, Ord, Eq, Hash)]
pub struct Data {
    pub mnat: u8,
    pub min: u8,
    pub sec: u8,
    pub stun: u8,
    pub tag: u8,
    pub yhre: u16,
    pub nano: u32,
}

impl<'a> std::fmt::Display for Data {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.to_chrono())
    }
}
impl<'a> std::fmt::Debug for Data {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", hex::encode(self.with_nanosecs()))
    }
}
impl Data {
    pub fn now() -> Data {
        Data::from_datetime(chrono::Utc::now())
    }
    pub fn to_chrono(&self) -> DateTime<Utc> {
        NaiveDateTime::new(
            NaiveDate::from_ymd_opt(self.yhre.into(), self.mnat.into(), self.tag.into()).unwrap(),
            NaiveTime::from_hms_nano_opt(
                self.stun.into(),
                self.min.into(),
                self.sec.into(),
                self.nano.into(),
            )
            .or(NaiveTime::from_hms_opt(
                self.stun.into(),
                self.min.into(),
                self.sec.into(),
            ))
            .unwrap_or_default(),
        )
        .and_utc()
    }
    pub fn from_datetime(chrono: DateTime<Utc>) -> Data {
        let tag: u8 = chrono.format("%d").to_string().parse().unwrap();
        let mnat: u8 = chrono.format("%m").to_string().parse().unwrap();
        let yhre: u16 = chrono.format("%Y").to_string().parse().unwrap();
        let stun: u8 = chrono.format("%H").to_string().parse().unwrap(); // HALLÖ SCOTTY (und SIEMENS - vieleicht ?!?!)
        let min: u8 = chrono.format("%M").to_string().parse().unwrap();
        let sec: u8 = chrono.format("%S").to_string().parse().unwrap();
        let nano: u32 = chrono.format("%f").to_string().parse().unwrap();

        Data {
            mnat: mnat,
            min: min,
            sec: sec,
            stun: stun,
            tag: tag,
            yhre: yhre,
            nano: nano,
        }
    }
    pub fn from_bytes_with_nanosecs(bytes: &[u8]) -> Data {
        let mut k: usize = 0;

        let mut nano_bytes = [0u8; 4];
        while k <= 3 {
            nano_bytes[k] = *&bytes[k];
            k += 1;
        }
        let nano = u32::from_be_bytes(nano_bytes);

        let mut yhre = [0u8; 2];
        while k <= 5 {
            yhre[k - 4] = *&bytes[k];
            k += 1;
        }
        let yhre = u16::from_be_bytes(yhre);
        let stun: u8 = *&bytes[k];

        k = k ^ 1;
        let min: u8 = bytes[k];

        k = (k << 1) ^ 0b110;
        let sec: u8 = bytes[k];

        k = k ^ 1;
        let tag: u8 = bytes[k];
        k = k ^ 0b11;
        let mnat: u8 = bytes[k];

        Data {
            mnat: mnat,
            min: min,
            sec: sec,
            stun: stun,
            tag: tag,
            yhre: yhre,
            nano: nano,
        }
    }
    pub fn from_bytes(bytes: &[u8]) -> Data {
        if bytes.len() < 8 {
            Data::from_bytes_without_nanosecs(bytes)
        } else {
            Data::from_bytes_with_nanosecs(bytes)
        }
    }
    pub fn from_bytes_without_nanosecs(bytes: &[u8]) -> Data {
        let mut k: usize = 0;

        let mut yhre = [0u8; 2];
        while k < 2 {
            yhre[k] = *&bytes[k];
            k += 1;
        }
        let yhre = u16::from_be_bytes(yhre);
        let stun: u8 = *&bytes[k];

        k = k ^ 1;
        let min: u8 = bytes[k];

        k = (k << 1) ^ 0b10;
        let sec: u8 = bytes[k];

        k = k ^ 1;
        let tag: u8 = bytes[k];
        k = k ^ 0b11;
        let mnat: u8 = bytes[k];

        Data {
            mnat: mnat,
            min: min,
            sec: sec,
            stun: stun,
            tag: tag,
            yhre: yhre,
            nano: 0,
        }
    }
    pub fn without_nanosecs(&self) -> Vec<u8> {
        let mut vec = Vec::<u8>::new();
        vec.extend_from_slice(&self.yhre.to_be_bytes());
        vec.extend_from_slice(&[self.stun, self.min, self.sec, self.tag, self.mnat]);
        vec
    }
    pub fn with_nanosecs(&self) -> Vec<u8> {
        let mut vec = Vec::<u8>::new();
        vec.extend_from_slice(&self.nano.to_be_bytes());
        vec.extend_from_slice(&self.yhre.to_be_bytes());
        vec.extend_from_slice(&[self.stun, self.min, self.sec, self.tag, self.mnat]);
        vec
    }
    pub fn oneway(&self, parse_data: &[u8]) -> Vec<u8> {
        let parse_datag = parse_data.len();
        let halb = parse_datag >> 1;

        let oneway: u64 = u64::from_str_radix(
            &(parse_data[0..halb]
                .into_iter()
                .zip(parse_data[halb + 1..].iter())
                .map(|(a, b)| format!("{:x}", (a ^ b)))
                .collect::<Vec<String>>()
                .join("")),
            16,
        )
        .unwrap();
        hex::decode(&format!("{:012x}", oneway)).unwrap()
    }
}

#[cfg(test)]
mod data_tests {
    use crate::data::Data;
    use chrono::DateTime;

    #[test]
    fn test_data_from_datetime() {
        let einschreibung =
            DateTime::parse_from_rfc3339("2024-02-25 10:10:07.101101000+00:00").unwrap();

        let data = Data::from_datetime(einschreibung.into());
        let without = data.without_nanosecs();
        let with = data.with_nanosecs();

        assert_eq!(without, &[7, 232, 10, 10, 7, 25, 2]);
        assert_eq!(hex::encode(&without), "07e80a0a071902",);
        assert_eq!(with, &[6, 6, 173, 200, 7, 232, 10, 10, 7, 25, 2]);
        assert_eq!(hex::encode(&with), "0606adc807e80a0a071902",);

        assert_eq!(data.oneway(&without.clone()), &[0, 0, 0, 0, 15, 24]);
        assert_eq!(hex::encode(&data.oneway(&without)), "000000000f18",);

        assert_eq!(data.oneway(&with.clone()), &[0, 0, 12, 202, 173, 21]);
        assert_eq!(hex::encode(&data.oneway(&with)), "00000ccaad15",);
    }

    #[test]
    fn test_data_from_bytes_with_nanosecs() {
        let data = Data::from_bytes_with_nanosecs(&[6, 6, 173, 200, 7, 232, 2, 25, 10, 10, 7]);
        let without = data.without_nanosecs();
        let with = data.with_nanosecs();

        assert_eq!(with, [6, 6, 173, 200, 7, 232, 2, 25, 10, 10, 7]);

        assert_eq!(without, [7, 232, 2, 25, 10, 10, 7]);

        assert_eq!(data.oneway(&without), [0, 0, 0, 0, 222, 37]);

        assert_eq!(data.oneway(&with), [0, 0, 65, 250, 124, 32]);
    }
    #[test]
    fn test_data_from_bytes_without_nanosecs() {
        let data = Data::from_bytes_without_nanosecs(&[7, 232, 2, 25, 10, 10, 7]);
        let without = data.without_nanosecs();
        let with = data.with_nanosecs();

        assert_eq!(without, [7, 232, 2, 25, 10, 10, 7]);

        assert_eq!(with, [0, 0, 0, 0, 7, 232, 2, 25, 10, 10, 7]);

        assert_eq!(data.oneway(&without), [0, 0, 0, 0, 222, 37]);

        assert_eq!(data.oneway(&with), [0, 0, 0, 33, 154, 160]);
    }
}
