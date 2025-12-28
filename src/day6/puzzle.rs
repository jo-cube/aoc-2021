use std::collections::HashMap;

pub fn solution<const N: usize>(reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    let init = reader
        .take(1)
        .nth(0)
        .unwrap()
        .as_ref()
        .split(",")
        .map(str::parse::<usize>)
        .map(Result::unwrap)
        .collect::<Box<[usize]>>();

    let mut memo = HashMap::<usize, usize>::new();
    init.iter()
        .map(|state| count_family_tree(&mut memo, *state, N))
        .sum()
}

fn count_family_tree(
    memo: &mut HashMap<usize, usize>,
    internal_timer: usize,
    days: usize,
) -> usize {
    if internal_timer >= days {
        return 1;
    }
    let days = days - internal_timer;
    if let Some(size) = memo.get(&days) {
        return *size;
    }
    let size = count_family_tree(memo, 7, days) + count_family_tree(memo, 8, days - 1);
    memo.insert(days, size);
    size
}

#[cfg(test)]
mod tests {
    use crate::day6::puzzle::solution;
    use crate::utils::read_multiline_string;

    #[test]
    fn sample_test() {
        let input = "
            3,4,3,1,2
        ";

        let answer = solution::<80>(read_multiline_string(input));
        assert_eq!(answer, 5934);

        let answer = solution::<256>(read_multiline_string(input));
        assert_eq!(answer, 26984457539);
    }
}
