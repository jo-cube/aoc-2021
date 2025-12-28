use std::fmt::Debug;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

pub fn read_file(path: impl AsRef<Path>) -> impl Iterator<Item = impl AsRef<str> + Debug> {
    let file = File::open(path).unwrap();
    let reader = BufReader::new(file);
    reader
        .lines()
        .map(Result::unwrap)
        .map(|it| it.trim().to_string())
}

pub fn read_multiline_string<'a>(
    string: &'a str,
) -> impl Iterator<Item = impl AsRef<str> + Debug + 'a> {
    string.trim().lines().map(str::trim)
}
