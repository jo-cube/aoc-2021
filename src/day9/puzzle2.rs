use std::collections::HashSet;

use crate::day9::puzzle1::{map_point, map_reader};

pub fn solution(reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    let map = map_reader(reader);

    let mut basins = Vec::new();
    let mut visited = HashSet::new();
    for i in 0..map.len() {
        for j in 0..map[0].len() {
            let (x, y) = (i as isize, j as isize);
            let val = map_point(x, y, &map);
            if val < map_point(x - 1, y, &map)
                && val < map_point(x, y - 1, &map)
                && val < map_point(x + 1, y, &map)
                && val < map_point(x, y + 1, &map)
            {
                basins.push(basin_size(i, j, &map, &mut visited));
            }
        }
    }

    basins.sort();
    basins.iter().rev().take(3).product()
}

fn basin_size(
    i: usize,
    j: usize,
    map: &Box<[Box<[u32]>]>,
    visited: &mut HashSet<(usize, usize)>,
) -> usize {
    if visited.contains(&(i, j)) {
        return 0;
    }
    visited.insert((i, j));
    let mut size = 1;
    let (x, y) = (i as isize, j as isize);
    if map_point(x - 1, y, &map) < 9 {
        size += basin_size(i - 1, j, map, visited);
    }
    if map_point(x, y - 1, &map) < 9 {
        size += basin_size(i, j - 1, map, visited);
    }
    if map_point(x + 1, y, &map) < 9 {
        size += basin_size(i + 1, j, map, visited);
    }
    if map_point(x, y + 1, &map) < 9 {
        size += basin_size(i, j + 1, map, visited);
    }
    size
}

#[cfg(test)]
mod tests {
    use crate::day9::puzzle2::solution;
    use crate::utils::read_multiline_string;

    #[test]
    fn sample_test() {
        let input = "
            2199943210
            3987894921
            9856789892
            8767896789
            9899965678
        ";

        let answer = solution(read_multiline_string(input));
        assert_eq!(answer, 1134);
    }
}
