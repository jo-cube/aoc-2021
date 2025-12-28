pub fn solution<const CRAB_ENGINEERING: bool>(
    reader: impl Iterator<Item = impl AsRef<str>>,
) -> usize {
    let positions = reader
        .take(1)
        .nth(0)
        .unwrap()
        .as_ref()
        .split(",")
        .map(str::parse::<usize>)
        .map(Result::unwrap)
        .collect::<Box<[usize]>>();

    let start = *positions.iter().min().unwrap_or(&0);
    let end = *positions.iter().max().unwrap_or(&0);

    local_minima_search::<CRAB_ENGINEERING>(&positions, start, end).1
}

fn calculate_fuel<const CRAB_ENGINEERING: bool>(positions: &[usize], ideal_pos: usize) -> usize {
    if CRAB_ENGINEERING {
        positions
            .iter()
            .map(|pos| pos.abs_diff(ideal_pos))
            .map(|pos| pos * (pos + 1) >> 1)
            .sum()
    } else {
        positions.iter().map(|pos| pos.abs_diff(ideal_pos)).sum()
    }
}

pub(super) fn local_minima_search<const CRAB_ENGINEERING: bool>(
    positions: &[usize],
    start: usize,
    end: usize,
) -> (usize, usize) {
    let mid = (start + end) >> 1;
    let mid_fuel = calculate_fuel::<CRAB_ENGINEERING>(positions, mid);

    let left_fuel = calculate_fuel::<CRAB_ENGINEERING>(positions, mid - 1);
    let right_fuel = calculate_fuel::<CRAB_ENGINEERING>(positions, mid + 1);

    if mid_fuel < left_fuel && mid_fuel > right_fuel {
        return local_minima_search::<CRAB_ENGINEERING>(positions, mid, end);
    } else if mid_fuel > left_fuel && mid_fuel < right_fuel {
        return local_minima_search::<CRAB_ENGINEERING>(positions, start, mid);
    } else if mid_fuel <= left_fuel && mid_fuel <= right_fuel {
        return (mid, mid_fuel);
    } else {
        panic!("unable to find a local minima");
    }
}

#[cfg(test)]
mod tests {
    use crate::day7::puzzle::solution;
    use crate::utils::read_multiline_string;

    #[test]
    fn sample_test() {
        let input = "
            16,1,2,0,4,2,7,1,2,14
        ";

        let answer = solution::<false>(read_multiline_string(input));
        assert_eq!(answer, 37);

        let answer = solution::<true>(read_multiline_string(input));
        assert_eq!(answer, 168);
    }
}
