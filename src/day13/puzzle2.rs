use std::cmp::{max, min};

use crate::day13::puzzle1::{fold, parse_tuple, Axis, Sheet};

pub fn solution(mut reader: impl Iterator<Item = impl AsRef<str>>) -> String {
    let mut sheet = reader
        .by_ref()
        .take_while(|line| line.as_ref().len() > 0)
        .map(parse_tuple)
        .collect::<Sheet>();

    for instruction in reader.by_ref() {
        let cmd = instruction.as_ref().split_once("=").unwrap();

        let axis = if cmd.0.ends_with("x") {
            Axis::X
        } else {
            Axis::Y
        };
        let fold_line = cmd.1.parse().unwrap();

        sheet = fold(&sheet, axis, fold_line);
    }

    draw_diagram(&sheet)
}

fn draw_diagram(sheet: &Sheet) -> String {
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (0, 0, isize::MIN, isize::MIN);
    for (i, j) in sheet {
        min_x = min(min_x, *i);
        min_y = min(min_y, *j);
        max_x = max(max_x, *i);
        max_y = max(max_y, *j);
    }

    let mut diagram: Vec<String> = (0..=max_y)
        .map(|_| (0..=max_x).map(|_| ".").collect())
        .collect();

    for (i, j) in sheet {
        let (i, j) = ((*i + min_x) as usize, (*j + min_y) as usize);
        diagram[j].replace_range(i..=i, "#");
    }

    diagram.join("\n")
}

#[cfg(test)]
mod tests {
    use crate::day13::puzzle2::solution;
    use crate::utils::read_multiline_string;

    #[test]
    fn sample_test() {
        let input = "
            6,10
            0,14
            9,10
            0,3
            10,4
            4,11
            6,0
            6,12
            4,1
            0,13
            10,12
            3,4
            3,0
            8,4
            1,10
            2,14
            8,10
            9,0
            
            fold along y=7
            fold along x=5
        ";

        let actual = solution(read_multiline_string(input));
        let expected = "\
            #####\n\
            #...#\n\
            #...#\n\
            #...#\n\
            #####\
        ";

        assert_eq!(actual, expected);
    }
}
