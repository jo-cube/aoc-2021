use crate::day15::dijkstra_sp::shortest_path;
use crate::day15::puzzle1::map_reader;

pub fn solution(reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    let map = map_reader(reader);

    let start = (0, 0);
    let end = (5 * map.len() - 1, 5 * map[0].len() - 1);

    let (h, b) = (map.len(), map[0].len());
    let dimensions = (h * 5, b * 5);

    let calculate_risk = |x: usize, y: usize| {
        let (i, j) = (x % h, y % b);
        let (p, q) = (x / h, y / b);
        let weight = p + q + map[i][j];
        if weight <= 9 {
            weight
        } else {
            weight - 9
        }
    };

    shortest_path(start, end, dimensions, &calculate_risk).unwrap()
}

#[cfg(test)]
mod tests {
    use crate::day15::puzzle2::solution;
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
        assert_eq!(answer, 315);
    }
}
