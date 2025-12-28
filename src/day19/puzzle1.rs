use crate::day19::probe::read_probe;

pub fn solution(reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    let probe = read_probe(reader);
    probe.unique_beacons().len()
}

#[cfg(test)]
mod tests {
    use crate::day19::puzzle1::solution;
    use crate::utils::read_file;

    #[test]
    fn sample_test() {
        let input_path = "src/day19/test.txt";

        let answer = solution(read_file(input_path));
        assert_eq!(answer, 79);
    }
}
