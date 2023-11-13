pub fn solution(reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    reader
        .flat_map(|it| {
            it.as_ref()
                .split("|")
                .nth(1)
                .unwrap()
                .trim()
                .split_whitespace()
                .map(str::len)
                .collect::<Vec<usize>>()
        })
        .filter(|it| *it == 2 || *it == 4 || *it == 3 || *it == 7)
        .count()
}

#[cfg(test)]
mod tests {
    use crate::day8::puzzle1::solution;
    use crate::utils::read_multiline_string;

    #[test]
    fn sample_test() {
        let input = "
            be cfbegad cbdgef fgaecd cgeb fdcge agebfd fecdb fabcd edb | fdgacbe cefdb cefbgd gcbe
            edbfga begcd cbg gc gcadebf fbgde acbgfd abcde gfcbed gfec | fcgedb cgb dgebacf gc
            fgaebd cg bdaec gdafb agbcfd gdcbef bgcad gfac gcb cdgabef | cg cg fdcagb cbg
            fbegcd cbd adcefb dageb afcb bc aefdc ecdab fgdeca fcdbega | efabcd cedba gadfec cb
            aecbfdg fbg gf bafeg dbefa fcge gcbea fcaegb dgceab fcbdga | gecf egdcabf bgf bfgea
            fgeab ca afcebg bdacfeg cfaedg gcfdb baec bfadeg bafgc acf | gebdcfa ecba ca fadegcb
            dbcfg fgd bdegcaf fgec aegbdf ecdfab fbedc dacgb gdcebf gf | cefg dcbef fcge gbcadfe
            bdfegc cbegaf gecbf dfcage bdacg ed bedf ced adcbefg gebcd | ed bcgafe cdgba cbgef
            egadfb cdbfeg cegd fecab cgb gbdefca cg fgcdab egfdb bfceg | gbdfcae bgc cg cgb
            gcafb gcf dcaebfg ecagb gf abcdeg gaef cafbge fdbac fegbdc | fgae cfgab fg bagce
        ";

        let answer = solution(read_multiline_string(input));
        assert_eq!(answer, 26);
    }
}
