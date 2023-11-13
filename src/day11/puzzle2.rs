use crate::day11::puzzle1::{map_reader, simulate_step};

pub fn solution(reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    let mut map = map_reader(reader);
    let mut step = 0;
    while map.iter().map(|row| row.iter().sum::<u32>()).sum::<u32>() != 0 {
        step += 1;
        simulate_step(&mut map, &mut 0);
    }
    step
}

#[cfg(test)]
mod tests {
    use crate::day11::puzzle2::solution;
    use crate::utils::read_multiline_string;

    #[test]
    fn sample_test() {
        let input = "
            5483143223
            2745854711
            5264556173
            6141336146
            6357385478
            4167524645
            2176841721
            6882881134
            4846848554
            5283751526
        ";

        let answer = solution(read_multiline_string(input));
        assert_eq!(answer, 195);
    }
}
