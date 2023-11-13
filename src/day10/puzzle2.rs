pub fn solution(reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    let mut scores = reader
        .map(completion_score)
        .filter(|it| *it > 0)
        .collect::<Vec<usize>>();
    scores.sort();
    let mid = scores.len() >> 1;
    scores[mid]
}

fn completion_score(line: impl AsRef<str>) -> usize {
    let mut stack = Vec::new();
    for token in line.as_ref().chars() {
        match token {
            '(' | '[' | '{' | '<' => {
                stack.push(token);
            }
            _ => match (stack.pop(), token) {
                (Some('('), ')') | (Some('['), ']') | (Some('{'), '}') | (Some('<'), '>') => {}
                _ => return 0,
            },
        }
    }
    let mut answer = 0;
    for token in stack.iter().rev() {
        answer = match token {
            '(' => 5 * answer + 1,
            '[' => 5 * answer + 2,
            '{' => 5 * answer + 3,
            '<' => 5 * answer + 4,
            _ => answer,
        }
    }
    answer
}

#[cfg(test)]
mod tests {
    use crate::day10::puzzle2::solution;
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
        assert_eq!(answer, 288957);
    }
}
