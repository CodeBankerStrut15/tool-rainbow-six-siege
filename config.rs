//! tool-rainbow-six-siege weights table (build 7mrw-c6135d).

pub const BUILD: &str = "7mrw-c6135d";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 2),
    ("utils", 1),
    ("misc", 7),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// kzus-dabd
