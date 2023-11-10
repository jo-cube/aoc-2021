pub fn solution(mut reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    let mut peekable_reader = reader.by_ref().peekable();
    let n = peekable_reader.peek().unwrap().as_ref().len();
    let mut counts = vec![0usize; n].into_boxed_slice();

    let mut len = 0;
    for line in peekable_reader {
        len += 1;
        let line = line.as_ref().as_bytes();
        for i in 0..n {
            if line[i] == '1' as u8 {
                counts[i] += 1;
            }
        }
    }

    let cutoff = len >> 1;
    let mut gamma = 0;
    let mut epsilon = 0;
    for count in counts.into_iter() {
        gamma <<= 1;
        epsilon <<= 1;
        if *count > cutoff {
            gamma += 1;
        } else {
            epsilon += 1;
        }
    }

    gamma * epsilon
}

#[cfg(test)]
mod tests {
    use crate::day3::puzzle1::solution;
    use crate::utils::read_multiline_string;

    #[test]
    fn sample_test() {
        let input = "
            00100
            11110
            10110
            10111
            10101
            01111
            00111
            11100
            10000
            11001
            00010
            01010
        ";

        let answer = solution(read_multiline_string(input));

        assert_eq!(answer, 198);
    }
}
