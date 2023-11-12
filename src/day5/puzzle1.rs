use std::cmp::{max, Ordering};
use std::collections::BTreeMap;

pub(super) struct Line((usize, usize), (usize, usize));

impl Line {
    pub fn new(x1: usize, y1: usize, x2: usize, y2: usize) -> Self {
        Line((x1, y1), (x2, y2))
    }

    fn is_vertical(&self) -> bool {
        self.0 .0 == self.1 .0
    }

    fn is_horizontal(&self) -> bool {
        self.0 .1 == self.1 .1
    }

    pub fn iter_points(&self) -> Box<dyn Iterator<Item = (usize, usize)>> {
        let count = max(self.1 .0.abs_diff(self.0 .0), self.1 .1.abs_diff(self.0 .1)) + 1;

        let iter = |v1: usize, v2: usize| -> Box<dyn Iterator<Item = usize>> {
            match v1.cmp(&v2) {
                Ordering::Less => Box::new((v1..=v2).into_iter()),
                Ordering::Equal => Box::new(std::iter::repeat(v1).take(count)),
                Ordering::Greater => Box::new((v2..=v1).rev().into_iter()),
            }
        };

        Box::new(iter(self.0 .0, self.1 .0).zip(iter(self.0 .1, self.1 .1)))
    }
}

impl<T: AsRef<str>> From<T> for Line {
    fn from(value: T) -> Self {
        let mut nums = value
            .as_ref()
            .split(" -> ")
            .flat_map(|point| point.split(","))
            .map(str::parse::<usize>)
            .map(Result::unwrap);

        let mut get_num = || nums.next().unwrap();
        Line::new(get_num(), get_num(), get_num(), get_num())
    }
}

pub fn solution(reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    let lines = reader
        .map(|it| it.as_ref().into())
        .filter(|it: &Line| it.is_vertical() || it.is_horizontal());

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
    use crate::day5::puzzle1::solution;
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

        assert_eq!(answer, 5);
    }
}
