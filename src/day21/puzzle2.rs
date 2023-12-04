use std::cmp::max;
use std::collections::HashMap;

use crate::day21::puzzle1::parse_starting_position;

pub fn solution(mut reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    let p1 = parse_starting_position(reader.next().unwrap());
    let p2 = parse_starting_position(reader.next().unwrap());

    let init_state = State {
        pawns: (p1, p2),
        scores: (0, 0),
        dice: 0,
        turn: true,
    };
    let mut memo = HashMap::new();
    let (w1, w2) = play(&mut memo, init_state, 0, 0);
    max(w1, w2)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct State {
    pawns: (usize, usize),
    scores: (usize, usize),
    dice: usize,
    turn: bool,
}

const MAX_SCORE: usize = 21;

fn play(
    memo: &mut HashMap<State, (usize, usize)>,
    state: State,
    count: usize,
    sum: usize,
) -> (usize, usize) {
    if state.scores.0 >= MAX_SCORE {
        return (1, 0);
    } else if state.scores.1 >= MAX_SCORE {
        return (0, 1);
    }

    if count < 3 {
        let s1 = spawn_universe(state, 1, state.turn);
        let s2 = spawn_universe(state, 2, state.turn);
        let s3 = spawn_universe(state, 3, state.turn);

        let (a1, b1) = play(memo, s1, count + 1, sum + s1.dice);
        let (a2, b2) = play(memo, s2, count + 1, sum + s2.dice);
        let (a3, b3) = play(memo, s3, count + 1, sum + s3.dice);

        (a1 + a2 + a3, b1 + b2 + b3)
    } else {
        let mut s = spawn_universe(state, 0, !state.turn);
        if state.turn {
            s.pawns.0 = ((s.pawns.0 + sum - 1) % 10) + 1;
            s.scores.0 += s.pawns.0;
        } else {
            s.pawns.1 = ((s.pawns.1 + sum - 1) % 10) + 1;
            s.scores.1 += s.pawns.1;
        }
        if memo.contains_key(&s) {
            return *memo.get(&s).unwrap();
        }
        let result = play(memo, s, 0, 0);
        memo.insert(s, result);
        result
    }
}

fn spawn_universe(state: State, dice: usize, turn: bool) -> State {
    State {
        dice,
        turn,
        ..state
    }
}

#[cfg(test)]
mod tests {
    use crate::day21::puzzle2::solution;
    use crate::utils::read_multiline_string;

    #[test]
    fn sample_test() {
        let input = "
            Player 1 starting position: 4
            Player 2 starting position: 8
        ";

        let answer = solution(read_multiline_string(input));
        assert_eq!(answer, 444356092776315);
    }
}
