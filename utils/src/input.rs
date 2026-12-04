use std::{fs, path::Path};

pub fn read_input(root: &str, day: u8) -> String {
    let path = Path::new(root)
        .join("inputs")
        .join(format!("day{day:02}.txt"));

    fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("Failed to read puzzle input at {}: {err}", path.display()))
}
