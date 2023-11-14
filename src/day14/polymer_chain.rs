use std::ops::Add;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PolymerChain {
    pub start: char,
    pub end: char,
    pub counts: [usize; 26],
}

fn char_indexer(ch: char) -> usize {
    ch as usize - 65
}

impl PolymerChain {
    pub fn new((start, end): (char, char)) -> Self {
        let mut counts = [0; 26];
        counts[char_indexer(start)] += 1;
        counts[char_indexer(end)] += 1;
        PolymerChain { start, end, counts }
    }
}

impl Add for PolymerChain {
    type Output = PolymerChain;

    fn add(self, rhs: Self) -> Self::Output {
        let mut counts = [0; 26];
        for i in 0..26 {
            counts[i] = self.counts[i] + rhs.counts[i];
        }
        counts[char_indexer(self.end)] -= 1;

        PolymerChain {
            start: self.start,
            end: rhs.end,
            counts,
        }
    }
}
