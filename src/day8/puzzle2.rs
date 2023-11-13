pub fn solution(reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    reader
        .map(|it| calculate_output_value(it.as_ref().to_string()))
        .sum()
}

fn calculate_output_value(entry: String) -> usize {
    let mut split = entry.split("|").map(str::trim);
    let (pattern, output) = (split.nth(0).unwrap(), split.nth(0).unwrap());

    let (mut one, mut four, mut seven, mut eight) = ("", "", "", "");
    for p in pattern.split_whitespace() {
        match p.len() {
            2 => one = p,
            4 => four = p,
            3 => seven = p,
            7 => eight = p,
            _ => {}
        }
    }

    let mut counts = [0; 7];
    for ch in pattern.chars().filter(|ch| ch.is_alphabetic()) {
        counts[(ch as u8 - 97) as usize] += 1;
    }

    let (mut b, mut e, mut f) = ('b', 'e', 'f');
    for ind in 0..7u8 {
        match counts[ind as usize] {
            6 => b = (97u8 + ind) as char,
            4 => e = (97u8 + ind) as char,
            9 => f = (97u8 + ind) as char,
            _ => {}
        }
    }

    let c = one.chars().filter(|ch| *ch != f).nth(0).unwrap();
    let d = four
        .chars()
        .filter(|ch| *ch != b && *ch != c && *ch != f)
        .nth(0)
        .unwrap();
    let a = seven
        .chars()
        .filter(|ch| *ch != f && *ch != c)
        .nth(0)
        .unwrap();
    let g = eight
        .chars()
        .filter(|ch| *ch != a && *ch != b && *ch != c && *ch != d && *ch != e && *ch != f)
        .nth(0)
        .unwrap();

    let mut value = "".to_string();
    for digit in output.split_whitespace() {
        let t = [
            &[a, b, c, e, f, g][..],
            &[c, f][..],
            &[a, c, d, e, g][..],
            &[a, c, d, f, g][..],
            &[b, c, d, f][..],
            &[a, b, d, f, g][..],
            &[a, b, d, e, f, g][..],
            &[a, c, f][..],
            &[a, b, c, d, e, f, g][..],
            &[a, b, c, d, f, g][..],
        ];
        t.iter()
            .enumerate()
            .filter(|(_, chars)| {
                digit.len() == chars.len() && chars.iter().all(|ch| digit.contains(*ch))
            })
            .nth(0)
            .iter()
            .for_each(|(ind, _)| value.push((*ind as u8 + 48u8) as char))
    }

    value.parse::<usize>().unwrap()
}

#[cfg(test)]
mod tests {
    use crate::day8::puzzle2::solution;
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
        assert_eq!(answer, 61229);
    }
}
