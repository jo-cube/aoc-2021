use std::collections::HashMap;

pub fn solution(mut reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    let map = read_bingo_numbers(&mut reader);

    let mut score = 0;
    let mut best_rank = usize::MAX;
    while let Some(_) = reader.by_ref().next() {
        let board: [[usize; 5]; 5] = read_bingo_board(&mut reader);

        let rank = board_rank(&map, &board).unwrap();
        if rank < best_rank {
            best_rank = rank;
            score = board_score(&map, &board, rank);
        }
    }

    score
}

pub(super) fn read_bingo_numbers(
    reader: &mut impl Iterator<Item = impl AsRef<str>>,
) -> HashMap<usize, usize> {
    reader
        .by_ref()
        .next()
        .unwrap()
        .as_ref()
        .split(",")
        .map(str::parse::<usize>)
        .map(Result::unwrap)
        .enumerate()
        .map(|(ind, val)| (val, ind))
        .collect::<HashMap<usize, usize>>()
}

pub(super) fn read_bingo_board(
    reader: &mut impl Iterator<Item = impl AsRef<str>>,
) -> [[usize; 5]; 5] {
    (0..5)
        .map(|_| {
            let row: [usize; 5] = reader
                .by_ref()
                .next()
                .unwrap()
                .as_ref()
                .split_whitespace()
                .map(str::parse::<usize>)
                .map(Result::unwrap)
                .collect::<Vec<usize>>()
                .try_into()
                .unwrap();
            row
        })
        .collect::<Vec<[usize; 5]>>()
        .try_into()
        .unwrap()
}

pub(super) fn board_rank(map: &HashMap<usize, usize>, board: &[[usize; 5]; 5]) -> Option<usize> {
    let mut best_rank = usize::MAX;
    for i in 0..5 {
        let mut row_rank = 0;
        let mut column_rank = 0;
        for j in 0..5 {
            let cell_rank = map.get(&board[i][j]).unwrap_or(&usize::MAX);
            row_rank = std::cmp::max(row_rank, *cell_rank);

            let cell_rank = map.get(&board[j][i]).unwrap_or(&usize::MAX);
            column_rank = std::cmp::max(column_rank, *cell_rank);
        }
        best_rank = std::cmp::min(best_rank, row_rank);
        best_rank = std::cmp::min(best_rank, column_rank);
    }

    Option::from(best_rank).filter(|it| *it != usize::MAX)
}

pub(super) fn board_score(
    map: &HashMap<usize, usize>,
    board: &[[usize; 5]; 5],
    rank: usize,
) -> usize {
    let mut score = 0;
    for i in 0..5 {
        for j in 0..5 {
            if *map.get(&board[i][j]).unwrap() > rank {
                score += board[i][j];
            }
        }
    }
    let final_number = map.iter().filter(|(_, r)| **r == rank).next().unwrap().0;
    score * final_number
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use crate::day4::puzzle1::{board_rank, board_score, solution};
    use crate::utils::read_multiline_string;

    #[test]
    fn util_tests() {
        let map = [7, 4, 9, 5, 11, 17, 23, 2, 0, 14, 21, 24]
            .iter()
            .copied()
            .enumerate()
            .map(|(ind, val)| (val, ind))
            .collect::<HashMap<usize, usize>>();

        let board = [
            [3, 15, 0, 2, 22],
            [9, 18, 13, 17, 5],
            [19, 8, 7, 25, 23],
            [20, 11, 10, 24, 4],
            [14, 21, 16, 12, 6],
        ];

        let answer = board_rank(&map, &board);
        assert_eq!(answer, None);

        let board = [
            [14, 21, 17, 24, 4],
            [10, 16, 15, 9, 19],
            [18, 8, 23, 26, 20],
            [22, 11, 13, 6, 5],
            [2, 0, 12, 3, 7],
        ];

        let answer = board_rank(&map, &board);
        assert_eq!(answer, Some(11));

        let map = [
            7, 4, 9, 5, 11, 17, 23, 2, 0, 14, 21, 24, 10, 16, 13, 6, 15, 25, 12, 22, 18, 20, 8, 19,
            3, 26, 1,
        ]
        .iter()
        .copied()
        .enumerate()
        .map(|(ind, val)| (val, ind))
        .collect::<HashMap<usize, usize>>();

        let answer = board_score(&map, &board, 11);
        assert_eq!(answer, 4512);
    }

    #[test]
    fn sample_test() {
        let input = "
            7,4,9,5,11,17,23,2,0,14,21,24,10,16,13,6,15,25,12,22,18,20,8,19,3,26,1
            
            22 13 17 11  0
             8  2 23  4 24
            21  9 14 16  7
             6 10  3 18  5
             1 12 20 15 19
            
             3 15  0  2 22
             9 18 13 17  5
            19  8  7 25 23
            20 11 10 24  4
            14 21 16 12  6
            
            14 21 17 24  4
            10 16 15  9 19
            18  8 23 26 20
            22 11 13  6  5
             2  0 12  3  7
        ";

        let answer = solution(read_multiline_string(input));

        assert_eq!(answer, 4512);
    }
}
