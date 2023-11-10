pub fn solution(reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    let mut count = 0;

    let parsed_reader = reader
        .map(|it| it.as_ref().parse::<usize>())
        .map(Result::unwrap);

    let arr = parsed_reader.collect::<Box<[usize]>>();

    let mut windowed_reader = arr.windows(3).map(|it| it[0] + it[1] + it[2]);

    let mut peak = windowed_reader.by_ref().next().unwrap();

    for depth in windowed_reader {
        if depth > peak {
            count += 1;
        }
        peak = depth;
    }

    count
}

#[cfg(test)]
mod tests {
    use crate::day1::puzzle2::solution;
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

        assert_eq!(answer, 5);
    }
}
