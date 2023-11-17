use std::ops::RangeInclusive;

pub fn solution(reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    let target_area = reader.take(1).next().unwrap().as_ref().to_string();
    let y_area = parse_range(target_area.split_whitespace().nth(3).unwrap());

    let depth = y_area.start();
    let max_y_velocity = depth.abs() as usize - 1;
    (max_y_velocity * (max_y_velocity + 1)) >> 1
}

pub(super) fn parse_range(string: &str) -> RangeInclusive<isize> {
    let range = &mut string[2..]
        .trim_end_matches(",")
        .split("..")
        .map(str::parse::<isize>)
        .map(Result::unwrap);
    range.next().unwrap()..=range.next().unwrap()
}

#[cfg(test)]
mod tests {
    use crate::day17::puzzle1::solution;
    use crate::utils::read_multiline_string;

    #[test]
    fn sample_test() {
        let input = "target area: x=20..30, y=-10..-5";
        let answer = solution(read_multiline_string(input));
        assert_eq!(answer, 45);
    }
}
