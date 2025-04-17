use regex::Regex;

pub fn expr() -> String {
    format!(
        "(?<t16>{})",
        [
            0x22,
            0x1A,
            0x16,
            0xF,
            0xE,
        ]
            .iter()
            .map(|x| format!("[a-f0-9]{{{}}}", (x - 1).to_string()))
            .collect::<Vec<_>>()
            .join("|")
    )
}
pub fn xp(s: impl std::fmt::Display) -> String {
    let s = s.to_string().to_lowercase();
    let expr = Regex::new(&expr()).unwrap();
    expr.captures(&s)
        .map(|c| c.name("t16").map(|c| c.as_str().to_string()).unwrap_or_default())
        .unwrap_or_default()
}

#[test]
fn test() {
    assert_eq!(expr(), "(?<t16>[a-f0-9]{33}|[a-f0-9]{25}|[a-f0-9]{21}|[a-f0-9]{14}|[a-f0-9]{13})");
    assert_eq!(xp("0x07e80a2e1f0b05"), "07e80a2e1f0b05");
    assert_eq!(xp("OO07e80a2e1f0b05"), "07e80a2e1f0b05");
    assert_eq!(xp("07e80a2e1f0b05OO"), "07e80a2e1f0b05");
    assert_eq!(xp("07e90026381104"), "07e90026381104");
}
