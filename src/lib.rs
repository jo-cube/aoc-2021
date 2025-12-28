pub mod day1;
pub mod day10;
pub mod day11;
pub mod day12;
pub mod day13;
pub mod day14;
pub mod day15;
pub mod day16;
pub mod day17;
pub mod day18;
pub mod day19;
pub mod day2;
pub mod day20;
pub mod day21;
pub mod day22;
pub mod day23;
pub mod day24;
pub mod day25;
pub mod day3;
pub mod day4;
pub mod day5;
pub mod day6;
pub mod day7;
pub mod day8;
pub mod day9;
pub mod utils;

pub fn add(left: usize, right: usize) -> usize {
    left + right
}

#[cfg(test)]
mod tests {
    use crate::utils::{read_file, read_multiline_string};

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

    #[ignore]
    #[test]
    fn day2() {
        let path = "src/day2/input.txt";

        let answer = day2::puzzle1::solution(read_file(path));
        assert_eq!(answer, 1427868);

        let answer = day2::puzzle2::solution(read_file(path));
        assert_eq!(answer, 1568138742);
    }

    #[ignore]
    #[test]
    fn day3() {
        let path = "src/day3/input.txt";

        let answer = day3::puzzle1::solution(read_file(path));
        assert_eq!(answer, 3885894);

        let answer = day3::puzzle2::solution(read_file(path));
        assert_eq!(answer, 4375225);
    }

    #[ignore]
    #[test]
    fn day4() {
        let path = "src/day4/input.txt";

        let answer = day4::puzzle1::solution(read_file(path));
        assert_eq!(answer, 4662);

        let answer = day4::puzzle2::solution(read_file(path));
        assert_eq!(answer, 12080);
    }

    #[ignore]
    #[test]
    fn day5() {
        let path = "src/day5/input.txt";

        let answer = day5::puzzle1::solution(read_file(path));
        assert_eq!(answer, 3990);

        let answer = day5::puzzle2::solution(read_file(path));
        assert_eq!(answer, 21305);
    }

    #[ignore]
    #[test]
    fn day6() {
        let path = "src/day6/input.txt";

        let answer = day6::puzzle::solution::<80>(read_file(path));
        assert_eq!(answer, 345793);

        let answer = day6::puzzle::solution::<256>(read_file(path));
        assert_eq!(answer, 1572643095893);
    }

    #[ignore]
    #[test]
    fn day7() {
        let path = "src/day7/input.txt";

        let answer = day7::puzzle::solution::<false>(read_file(path));
        assert_eq!(answer, 352997);

        let answer = day7::puzzle::solution::<true>(read_file(path));
        assert_eq!(answer, 101571302);
    }

    #[ignore]
    #[test]
    fn day8() {
        let path = "src/day8/input.txt";

        let answer = day8::puzzle1::solution(read_file(path));
        assert_eq!(answer, 272);

        let answer = day8::puzzle2::solution(read_file(path));
        assert_eq!(answer, 1007675);
    }

    #[ignore]
    #[test]
    fn day9() {
        let path = "src/day9/input.txt";

        let answer = day9::puzzle1::solution(read_file(path));
        assert_eq!(answer, 465);

        let answer = day9::puzzle2::solution(read_file(path));
        assert_eq!(answer, 1269555);
    }

    #[ignore]
    #[test]
    fn day10() {
        let path = "src/day10/input.txt";

        let answer = day10::puzzle1::solution(read_file(path));
        assert_eq!(answer, 389589);

        let answer = day10::puzzle2::solution(read_file(path));
        assert_eq!(answer, 1190420163);
    }

    #[ignore]
    #[test]
    fn day11() {
        let path = "src/day11/input.txt";

        let answer = day11::puzzle1::solution(read_file(path));
        assert_eq!(answer, 1608);

        let answer = day11::puzzle2::solution(read_file(path));
        assert_eq!(answer, 214);
    }

    #[ignore]
    #[test]
    fn day12() {
        let path = "src/day12/input.txt";

        let answer = day12::puzzle1::solution(read_file(path));
        assert_eq!(answer, 3510);

        let answer = day12::puzzle2::solution(read_file(path));
        assert_eq!(answer, 122880);
    }

    #[ignore]
    #[test]
    fn day13() {
        let path = "src/day13/input.txt";

        let answer = day13::puzzle1::solution(read_file(path));
        assert_eq!(answer, 745);

        let answer = day13::puzzle2::solution(read_file(path));

        let actual = read_multiline_string(&answer).map(|line| line.as_ref().to_string());
        let expected = read_file("src/day13/output2.txt").map(|line| line.as_ref().to_string());
        assert!(actual.eq(expected));
    }

    #[ignore]
    #[test]
    fn day14() {
        let path = "src/day14/input.txt";

        let answer = day14::puzzle::solution::<10>(read_file(path));
        assert_eq!(answer, 2602);

        let answer = day14::puzzle::solution::<40>(read_file(path));
        assert_eq!(answer, 2942885922173);
    }

    #[ignore]
    #[test]
    fn day15() {
        let path = "src/day15/input.txt";

        let answer = day15::puzzle1::solution(read_file(path));
        assert_eq!(answer, 589);

        let answer = day15::puzzle2::solution(read_file(path));
        assert_eq!(answer, 2885);
    }

    #[ignore]
    #[test]
    fn day16() {
        let path = "src/day16/input.txt";

        let answer = day16::puzzle1::solution(read_file(path));
        assert_eq!(answer, 1012);

        let answer = day16::puzzle2::solution(read_file(path));
        assert_eq!(answer, 2223947372407);
    }

    #[ignore]
    #[test]
    fn day17() {
        let path = "src/day17/input.txt";

        let answer = day17::puzzle1::solution(read_file(path));
        assert_eq!(answer, 3570);

        let answer = day17::puzzle2::solution(read_file(path));
        assert_eq!(answer, 1919);
    }

    #[ignore]
    #[test]
    fn day18() {
        let path = "src/day18/input.txt";

        let answer = day18::puzzle1::solution(read_file(path));
        assert_eq!(answer, 4111);

        let answer = day18::puzzle2::solution(read_file(path));
        assert_eq!(answer, 4917);
    }

    #[ignore]
    #[test]
    fn day19() {
        let path = "src/day19/input.txt";

        let answer = day19::puzzle1::solution(read_file(path));
        assert_eq!(answer, 320);

        let answer = day19::puzzle2::solution(read_file(path));
        assert_eq!(answer, 9655);
    }

    #[ignore]
    #[test]
    fn day20() {
        let path = "src/day20/input.txt";

        let answer = day20::puzzle::solution::<2>(read_file(path));
        assert_eq!(answer, 5663);

        let answer = day20::puzzle::solution::<50>(read_file(path));
        assert_eq!(answer, 19638);
    }

    #[ignore]
    #[test]
    fn day21() {
        let path = "src/day21/input.txt";

        let answer = day21::puzzle1::solution(read_file(path));
        assert_eq!(answer, 671580);

        let answer = day21::puzzle2::solution(read_file(path));
        assert_eq!(answer, 912857726749764);
    }

    #[ignore]
    #[test]
    fn day22() {
        let path = "src/day22/input.txt";

        let answer = day22::puzzle1::solution(read_file(path));
        assert_eq!(answer, 611176);

        let answer = day22::puzzle2::solution(read_file(path));
        assert_eq!(answer, 1201259791805392);
    }

    #[ignore]
    #[test]
    fn day23() {
        let path = "src/day23/input.txt";

        let answer = day23::puzzle::solution::<2>(read_file(path));
        assert_eq!(answer, 13066);

        let answer = day23::puzzle::solution::<4>(read_file(path));
        assert_eq!(answer, 47328);
    }

    #[ignore]
    #[test]
    fn day24() {
        let path = "src/day24/input.txt";

        let answer = day24::puzzle::solution::<true>(read_file(path));
        assert_eq!(answer, 89913949293989);

        let answer = day24::puzzle::solution::<false>(read_file(path));
        assert_eq!(answer, 12911816171712);
    }

    #[ignore]
    #[test]
    fn day25() {
        let path = "src/day25/input.txt";

        let answer = day25::puzzle::solution(read_file(path));
        assert_eq!(answer, 419);
    }
}
