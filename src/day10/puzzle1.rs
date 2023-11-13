pub fn solution(reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    reader.map(error_score).sum()
}

fn error_score(line: impl AsRef<str>) -> usize {
    let mut stack = Vec::new();
    for token in line.as_ref().chars() {
        match token {
            '(' | '[' | '{' | '<' => {
                stack.push(token);
            }
            _ => match (stack.pop(), token) {
                (Some('('), ')') | (Some('['), ']') | (Some('{'), '}') | (Some('<'), '>') => {}
                (_, ')') => return 3,
                (_, ']') => return 57,
                (_, '}') => return 1197,
                (_, '>') => return 25137,
                _ => {}
            },
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use crate::day10::puzzle1::solution;
    use crate::utils::read_multiline_string;

    #[test]
    fn sample_test() {
        let input = "
            [({(<(())[]>[[{[]{<()<>>
            [(()[<>])]({[<{<<[]>>(
            {([(<{}[<>[]}>{[]{[(<()>
            (((({<>}<{<{<>}{[]{[]{}
            [[<[([]))<([[{}[[()]]]
            [{[{({}]{}}([{[{{{}}([]
            {<[[]]>}<{[{[{[]{()[[[]
            [<(<(<(<{}))><([]([]()
            <{([([[(<>()){}]>(<<{{
            <{([{{}}[<[[[<>{}]]]>[]]
        ";

        let answer = solution(read_multiline_string(input));
        assert_eq!(answer, 26397);
    }
}
