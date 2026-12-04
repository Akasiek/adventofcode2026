use anyhow::{Context, Result};
use std::fmt::Display;
use std::fs;
use std::path::Path;
use std::time::Instant;

pub fn run_part<T: Display, F: FnOnce() -> T>(part_name: &str, func: F) {
    let start = Instant::now();
    let result = func();
    let duration = start.elapsed();
    println!("[{}] Result: {}", part_name, result);
    println!("[{}] Time: {:?}", part_name, duration);
}

pub fn read_input(file: &str) -> Result<String> {
    let input_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(Path::new(file).parent().unwrap())
        .join("input.txt");

    read_input_from_file(&input_path)
}

pub fn read_input_from_file(path: impl AsRef<Path>) -> Result<String> {
    fs::read_to_string(&path)
        .with_context(|| format!("Failed to read input file: {:?}", path.as_ref()))
}

#[macro_export]
macro_rules! day_main {
    ($part_one:ident, $part_two:ident) => {
        fn main() -> anyhow::Result<()> {
            let input = $crate::utils::read_input(file!())?;

            $crate::utils::run_part("Part First", || $part_one(&input).unwrap());
            $crate::utils::run_part("Part Two", || $part_two(&input).unwrap());

            Ok(())
        }
    };
}