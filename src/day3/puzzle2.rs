const ZERO: u8 = '0' as u8;
const ONE: u8 = '1' as u8;

pub fn solution<T: AsRef<str>>(mut reader: impl Iterator<Item = T>) -> usize {
    let readings = reader.by_ref().collect::<Box<[T]>>();
    let report = readings
        .as_ref()
        .iter()
        .map(AsRef::as_ref)
        .collect::<Box<[&str]>>();

    let relation = |counts: [i32; 2]| if counts[1] >= counts[0] { ONE } else { ZERO };
    let oxygen_rating = find_rating(0, report.clone(), relation);

    let relation = |counts: [i32; 2]| if counts[0] <= counts[1] { ZERO } else { ONE };
    let carbon_rating = find_rating(0, report.clone(), relation);

    oxygen_rating * carbon_rating
}

fn find_rating(ind: usize, report: Box<[&str]>, relation: fn([i32; 2]) -> u8) -> usize {
    if report.len() == 1 {
        return usize::from_str_radix(report[0], 2).unwrap();
    }
    let mut counts = [0, 0];

    for line in report.iter().map(|it| it.as_bytes()) {
        counts[if line[ind] == ONE { 1 } else { 0 }] += 1;
    }

    let anchor = relation(counts);

    let filtered_report = report
        .iter()
        .copied()
        .filter(|it| it.as_bytes()[ind] == anchor)
        .collect::<Box<[&str]>>();

    find_rating(ind + 1, filtered_report, relation)
}

#[cfg(test)]
mod tests {
    use crate::day3::puzzle2::solution;
    use crate::utils::read_multiline_string;

    #[test]
    fn sample_test() {
        let input = "
            00100
            11110
            10110
            10111
            10101
            01111
            00111
            11100
            10000
            11001
            00010
            01010
        ";

        let answer = solution(read_multiline_string(input));

        assert_eq!(answer, 230);
    }
}
