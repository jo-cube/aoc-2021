use std::collections::HashSet;
use std::ops::RangeInclusive;

use crate::day17::puzzle1::parse_range;

pub fn solution(reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    let line = reader.take(1).next().unwrap().as_ref().to_string();
    let mut parts = line.split_whitespace().skip(2);
    let x_area = parse_range(parts.next().unwrap());
    let y_area = parse_range(parts.next().unwrap());

    let xv_map = map_x_velocities(&x_area);
    let yv_map = map_y_velocities(&y_area);

    let mut result = HashSet::new();
    for (yv, y_times) in &yv_map {
        for time in y_times {
            for (xv, x_times) in &xv_map {
                if x_times.contains(time) {
                    result.insert((*xv, *yv));
                }
            }
        }
    }

    result.len()
}

fn map_x_velocities(x_area: &RangeInclusive<isize>) -> Vec<(isize, RangeInclusive<usize>)> {
    let mut mapping = Vec::<(isize, RangeInclusive<usize>)>::new();
    for v in 1..=(*x_area.end()) {
        let mut x = 0;
        let mut times = Vec::new();
        for (t, i) in (0..=v).rev().enumerate() {
            if x_area.contains(&x) {
                times.push(t);
            }
            x += i;
        }
        if !times.is_empty() {
            let (min, max) = (*times.iter().min().unwrap(), *times.iter().max().unwrap());
            if max == v.abs() as usize {
                mapping.push((v, min..=usize::MAX))
            } else {
                mapping.push((v, min..=max))
            }
        }
    }
    mapping
}

fn map_y_velocities(y_area: &RangeInclusive<isize>) -> Vec<(isize, Vec<usize>)> {
    let mut mapping = Vec::<(isize, Vec<usize>)>::new();
    for v in (*y_area.start())..=(y_area.start().abs()) {
        let mut y = 0;
        let mut times = Vec::new();
        let mut t = 0usize;
        let mut w = v;
        while y >= *y_area.start() {
            if y_area.contains(&y) {
                times.push(t);
            }
            y += w;
            t += 1;
            w -= 1;
        }
        if !times.is_empty() {
            mapping.push((v, times));
        }
    }
    mapping
}

#[cfg(test)]
mod tests {
    use crate::day17::puzzle2::solution;
    use crate::utils::read_multiline_string;

    #[test]
    fn sample_test() {
        let input = "target area: x=20..30, y=-10..-5";
        let answer = solution(read_multiline_string(input));
        assert_eq!(answer, 112);
    }
}
