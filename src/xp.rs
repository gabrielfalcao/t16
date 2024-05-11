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

use regex::Regex;

pub fn expr() -> String {
    format!("(?<t16>{})", [0xe, 0x16, 0x1a, 0x22].iter().map(|x|format!("[a-f0-9]{{{}}}",x.to_string())).collect::<Vec<_>>().join("|"))
}
pub fn xp(s: impl Into<String>) -> String {
    let s = s.into().to_lowercase();
    let expr = Regex::new(&expr()).unwrap();
    expr.captures(&s).map(|c|c.name("t16").map(|c|c.as_str().to_string()).unwrap_or_default()).unwrap_or_default()
    // expr.find(&s).map(|c|c.as_str().to_string()).unwrap_or_default()
}


#[test]
fn test() {
    assert_eq!(expr(), "(?<t16>[a-f0-9]{14}|[a-f0-9]{22}|[a-f0-9]{26}|[a-f0-9]{34})");
    assert_eq!(xp("0x07e80a2e1f0b05"), "07e80a2e1f0b05");
    assert_eq!(xp("OO07e80a2e1f0b05"), "07e80a2e1f0b05");
    assert_eq!(xp("07e80a2e1f0b05OO"), "07e80a2e1f0b05");
}
