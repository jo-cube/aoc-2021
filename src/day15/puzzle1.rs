use crate::day15::dijkstra_sp::shortest_path;

pub fn solution(reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    let map = map_reader(reader);

    let start = (0, 0);
    let end = (map.len() - 1, map[0].len() - 1);
    let dimensions = (map.len(), map[0].len());

    let calculate_risk = |x: usize, y: usize| map[x][y];

    shortest_path(start, end, dimensions, &calculate_risk).unwrap()
}

pub(super) fn map_reader(reader: impl Iterator<Item = impl AsRef<str>>) -> Box<[Box<[usize]>]> {
    reader
        .map(|line| {
            line.as_ref()
                .chars()
                .map(|ch| ch.to_digit(10).unwrap() as usize)
                .collect::<Box<[usize]>>()
        })
        .collect::<Box<[Box<[usize]>]>>()
}

#[cfg(test)]
mod tests {
    use crate::day15::puzzle1::solution;
    use crate::utils::read_multiline_string;

    #[test]
    fn sample_test() {
        let input = "
            1163751742
            1381373672
            2136511328
            3694931569
            7463417111
            1319128137
            1359912421
            3125421639
            1293138521
            2311944581
        ";

        let answer = solution(read_multiline_string(input));
        assert_eq!(answer, 40);
    }
}
