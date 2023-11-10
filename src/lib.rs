pub mod day1;
pub mod utils;

pub fn add(left: usize, right: usize) -> usize {
    left + right
}

#[cfg(test)]
mod tests {
    use crate::utils::read_file;

    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }

    #[ignore]
    #[test]
    fn day1() {
        let path = "src/day1/input.txt";

        let answer = day1::puzzle1::solution(read_file(path));
        assert_eq!(answer, 1195);

        let answer = day1::puzzle2::solution(read_file(path));
        assert_eq!(answer, 1235);
    }
}
