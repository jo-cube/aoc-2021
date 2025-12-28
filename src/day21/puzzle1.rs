use std::cmp::min;

pub fn solution(mut reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    let mut p1 = parse_starting_position(reader.next().unwrap());
    let mut p2 = parse_starting_position(reader.next().unwrap());

    let mut turn = true;
    let mut dice = 0;
    let mut rolls = 0;
    let (mut score1, mut score2) = (0, 0);

    let mut roll_dice = || {
        rolls += 1;
        dice = (dice % 100) + 1;
        dice
    };

    while score1 < 1000 && score2 < 1000 {
        let count = roll_dice() + roll_dice() + roll_dice();
        if turn {
            p1 = ((p1 - 1 + count) % 10) + 1;
            score1 += p1;
        } else {
            p2 = ((p2 - 1 + count) % 10) + 1;
            score2 += p2;
        }
        turn = !turn;
    }

    min(score1, score2) * rolls
}

pub(super) fn parse_starting_position(line: impl AsRef<str>) -> usize {
    line.as_ref()
        .split_once(":")
        .unwrap()
        .1
        .trim()
        .parse()
        .unwrap()
}

#[cfg(test)]
mod tests {
    use crate::day21::puzzle1::solution;
    use crate::utils::read_multiline_string;

    #[test]
    fn sample_test() {
        let input = "
            Player 1 starting position: 4
            Player 2 starting position: 8
        ";

        let answer = solution(read_multiline_string(input));
        assert_eq!(answer, 739785);
    }
}
