pub fn solution(reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    let mut count = 0;

    let mut parsed_reader = reader
        .map(|it| it.as_ref().parse::<usize>())
        .map(Result::unwrap);

    let mut peak = parsed_reader.by_ref().next().unwrap();

    for depth in parsed_reader {
        if depth > peak {
            count += 1;
        }
        peak = depth;
    }

    count
}

#[cfg(test)]
mod tests {
    use crate::day1::puzzle1::solution;
    use crate::utils::read_multiline_string;

    #[test]
    fn sample_test() {
        let input = "
            199
            200
            208
            210
            200
            207
            240
            269
            260
            263
        ";

        let answer = solution(read_multiline_string(input));

        assert_eq!(answer, 7);
    }
}
