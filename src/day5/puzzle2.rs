use std::collections::BTreeMap;

use crate::day5::puzzle1::Line;

pub fn solution(reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    let lines = reader.map(|it| Line::from(it.as_ref()));

    let mut counts: BTreeMap<(usize, usize), usize> = BTreeMap::new();

    for line in lines {
        for point in line.iter_points() {
            let count = counts.get(&point).unwrap_or(&0) + 1;
            counts.insert(point, count);
        }
    }

    counts.iter().filter(|(_, count)| **count > 1).count()
}

#[cfg(test)]
mod tests {
    use crate::day5::puzzle2::solution;
    use crate::utils::read_multiline_string;

    #[test]
    fn sample_test() {
        let input = "
            0,9 -> 5,9
            8,0 -> 0,8
            9,4 -> 3,4
            2,2 -> 2,1
            7,0 -> 7,4
            6,4 -> 2,0
            0,9 -> 2,9
            3,4 -> 1,4
            0,0 -> 8,8
            5,5 -> 8,2
        ";

        let answer = solution(read_multiline_string(input));

        assert_eq!(answer, 12);
    }
}
