pub fn solution(reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    let mut map = map_reader(reader);
    let mut flashes = 0;
    for _ in 0..100 {
        simulate_step(&mut map, &mut flashes);
    }
    flashes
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

pub(super) fn update_point(x: isize, y: isize, map: &mut Box<[Box<[u32]>]>) {
    if x < 0 || y < 0 || x >= map.len() as isize || y >= map[0].len() as isize {
    } else {
        let (i, j) = (x as usize, y as usize);
        if map[i][j] != 0 {
            map[i][j] += 1;
        }
    }
}

pub(super) fn simulate_step(map: &mut Box<[Box<[u32]>]>, flashes: &mut usize) {
    for i in 0..map.len() {
        for j in 0..map[0].len() {
            map[i][j] += 1;
        }
    }

    let mut changed = true;
    while changed {
        changed = false;
        for i in 0..map.len() {
            for j in 0..map[0].len() {
                if map[i][j] > 9 {
                    map[i][j] = 0;
                    *flashes += 1;
                    let (x, y) = (i as isize, j as isize);
                    for m in -1..=1 {
                        for n in -1..=1 {
                            if !(m == 0 && n == 0) {
                                update_point(x + m, y + n, map);
                            }
                        }
                    }
                    changed = true;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::day11::puzzle1::solution;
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
        assert_eq!(answer, 1656);
    }
}
