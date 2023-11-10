pub fn solution(reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    let (mut x, mut y) = (0, 0);

    for line in reader {
        let line = line.as_ref();
        let mut split = line.split_whitespace();

        let (command, val) = (
            split.next().unwrap(),
            split.next().unwrap().parse::<usize>().unwrap(),
        );

        match (command, val) {
            ("forward", val) => x += val,
            ("down", val) => y += val,
            ("up", val) => y -= val,
            _ => panic!("incorrect input"),
        }
    }

    x * y
}

#[cfg(test)]
mod tests {
    use crate::day2::puzzle1::solution;
    use crate::utils::read_multiline_string;

    #[test]
    fn sample_test() {
        let input = "
            forward 5
            down 5
            forward 8
            up 3
            down 8
            forward 2
        ";

        let answer = solution(read_multiline_string(input));

        assert_eq!(answer, 150);
    }
}
