use std::collections::{HashMap, HashSet};

use crate::day14::polymer_chain::PolymerChain;

type Memo = HashMap<(char, char, u32), PolymerChain>;
type Rules = HashMap<(char, char), char>;

pub fn solution<const N: u32>(mut reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    let template = reader
        .by_ref()
        .next()
        .unwrap()
        .as_ref()
        .chars()
        .collect::<Box<[char]>>();

    let rules = reader.skip(1).map(parse_rule).collect::<Rules>();

    let charset = rules
        .iter()
        .map(|((ch, _), _)| *ch)
        .collect::<HashSet<char>>();

    let mut memo: Memo = HashMap::new();

    let PolymerChain { mut counts, .. } = template
        .windows(2)
        .map(|it| (it[0], it[1]))
        .map(|pair| count_polymers(&mut memo, &rules, pair, N))
        .reduce(|acc, val| acc + val)
        .unwrap();

    counts.sort();
    counts[25] - counts[26 - charset.len()]
}

fn parse_rule(line: impl AsRef<str>) -> ((char, char), char) {
    let (pair, element) = line.as_ref().split_once(" -> ").unwrap();
    let at_index = |string: &str, ind: usize| string.chars().nth(ind).unwrap();

    ((at_index(pair, 0), at_index(pair, 1)), at_index(element, 0))
}

fn count_polymers(memo: &mut Memo, rules: &Rules, pair: (char, char), depth: u32) -> PolymerChain {
    let (start, end) = pair;
    if depth == 0 {
        return PolymerChain::new((start, end));
    }
    let key = (start, end, depth);
    if let Some(counts) = memo.get(&key) {
        return counts.clone();
    }

    let element = *rules.get(&pair).unwrap();
    let left = count_polymers(memo, rules, (start, element), depth - 1);
    let right = count_polymers(memo, rules, (element, end), depth - 1);

    let counts = left + right;
    memo.insert(key, counts.clone());
    counts
}

#[cfg(test)]
mod tests {
    use crate::day14::puzzle::solution;
    use crate::utils::read_multiline_string;

    #[test]
    fn sample_test() {
        let input = "
            NNCB
            
            CH -> B
            HH -> N
            CB -> H
            NH -> C
            HB -> C
            HC -> B
            HN -> C
            NN -> C
            BH -> H
            NC -> B
            NB -> B
            BN -> B
            BB -> N
            BC -> B
            CC -> N
            CN -> C
        ";

        let answer = solution::<10>(read_multiline_string(input));
        assert_eq!(answer, 1588);

        let answer = solution::<40>(read_multiline_string(input));
        assert_eq!(answer, 2188189693529);
    }
}
