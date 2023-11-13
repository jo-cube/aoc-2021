pub fn solution(reader: impl Iterator<Item = impl AsRef<str>>) -> u32 {
    let map = map_reader(reader);

    let mut result = 0;
    for i in 0..map.len() {
        for j in 0..map[0].len() {
            let (i, j) = (i as isize, j as isize);
            let val = map_point(i, j, &map);
            if val < map_point(i - 1, j, &map)
                && val < map_point(i, j - 1, &map)
                && val < map_point(i + 1, j, &map)
                && val < map_point(i, j + 1, &map)
            {
                result += val + 1;
            }
        }
    }
    result
}

pub(super) fn map_reader(reader: impl Iterator<Item = impl AsRef<str>>) -> Box<[Box<[u32]>]> {
    reader
        .map(|line| {
            line.as_ref()
                .chars()
                .map(|ch| ch.to_digit(10).unwrap())
                .collect::<Box<[u32]>>()
        })
        .collect::<Box<[Box<[u32]>]>>()
}

pub(super) fn map_point(x: isize, y: isize, map: &Box<[Box<[u32]>]>) -> u32 {
    if x < 0 || y < 0 || x >= map.len() as isize || y >= map[0].len() as isize {
        u32::MAX
    } else {
        map[x as usize][y as usize]
    }
}

#[cfg(test)]
mod tests {
    use crate::day9::puzzle1::solution;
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
        assert_eq!(answer, 15);
    }
}
