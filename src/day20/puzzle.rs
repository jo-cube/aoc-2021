use crate::day20::image::read_image;

pub fn solution<const TIMES: usize>(reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    let image = read_image(reader, TIMES);
    image.enhance().pixels.len()
}

#[cfg(test)]
mod tests {
    use crate::day20::puzzle::solution;
    use crate::utils::read_multiline_string;

    #[test]
    fn sample_test() {
        let input = "
            ..#.#..#####.#.#.#.###.##.....###.##.#..###.####..#####..#....#..#..##..###..######.###...####..#..#####..##..#.#####...##.#.#..#.##..#.#......#.###.######.###.####...#.##.##..#..#..#####.....#.#....###..#.##......#.....#..#..#..##..#...##.######.####.####.#.#...#.......#..#.#.#...####.##.#......#..#...##.#.##..#...##.#.##..###.#......#.#.......#.#.#.####.###.##...#.....####.#..#..#.##.#....##..#.####....##...##..#...#......#.#.......#.......##..####..#...#.#.#...##..#.#..###..#####........#..####......#..#
            
            #..#.
            #....
            ##..#
            ..#..
            ..###
        ";

        let answer = solution::<2>(read_multiline_string(input));
        assert_eq!(answer, 35);

        let answer = solution::<50>(read_multiline_string(input));
        assert_eq!(answer, 3351);
    }
}
