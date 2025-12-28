use std::collections::HashSet;

pub(super) type Sheet = HashSet<(isize, isize)>;

pub(super) enum Axis {
    X,
    Y,
}

pub fn solution(mut reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    let sheet = reader
        .by_ref()
        .take_while(|line| line.as_ref().len() > 0)
        .map(parse_tuple)
        .collect::<Sheet>();

    let binding = reader.by_ref().next().unwrap();
    let first_fold = binding.as_ref().split_once("=").unwrap();

    let axis = if first_fold.0.ends_with("x") {
        Axis::X
    } else {
        Axis::Y
    };
    let fold_line = first_fold.1.parse().unwrap();

    let folded_sheet = fold(&sheet, axis, fold_line);
    folded_sheet.len()
}

pub(super) fn parse_tuple(line: impl AsRef<str>) -> (isize, isize) {
    let (n1, n2) = line.as_ref().split_once(",").unwrap();
    (n1.parse().unwrap(), n2.parse().unwrap())
}

pub(super) fn fold(sheet: &Sheet, axis: Axis, line: isize) -> Sheet {
    sheet
        .iter()
        .map(|(x, y)| match axis {
            Axis::X => {
                if *x > line {
                    (2 * line - x, *y)
                } else {
                    (*x, *y)
                }
            }
            Axis::Y => {
                if *y > line {
                    (*x, 2 * line - y)
                } else {
                    (*x, *y)
                }
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::day13::puzzle1::solution;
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

        let answer = solution(read_multiline_string(input));

        assert_eq!(answer, 17);
    }
}
