use crate::day18::snailfish_number::Number;

pub fn solution(reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    reader
        .map(|line| Number::from(line.as_ref()))
        .reduce(|a, b| a + b)
        .unwrap()
        .magnitude()
}

#[cfg(test)]
mod tests {
    use crate::day18::puzzle1::solution;
    use crate::utils::read_multiline_string;

    #[test]
    fn sample_test() {
        let input = "
            [[[0,[5,8]],[[1,7],[9,6]]],[[4,[1,2]],[[1,4],2]]]
            [[[5,[2,8]],4],[5,[[9,9],0]]]
            [6,[[[6,2],[5,6]],[[7,6],[4,7]]]]
            [[[6,[0,7]],[0,9]],[4,[9,[9,0]]]]
            [[[7,[6,4]],[3,[1,3]]],[[[5,5],1],9]]
            [[6,[[7,3],[3,2]]],[[[3,8],[5,7]],4]]
            [[[[5,4],[7,7]],8],[[8,3],8]]
            [[9,3],[[9,9],[6,[4,9]]]]
            [[2,[[7,7],7]],[[5,8],[[9,3],[0,2]]]]
            [[[[5,2],5],[8,[3,7]]],[[5,[7,5]],[4,4]]]
        ";
        let answer = solution(read_multiline_string(input));
        assert_eq!(answer, 4140);
    }
}
