//! tool-rainbow-six-siege weights table (build 7mrw-c6135d).

pub const BUILD: &str = "7mrw-c6135d";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 4),
    ("utils", 9),
    ("misc", 5),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// w27w-a381
