use crate::day25::seafloor::Seafloor;

pub fn solution(reader: impl Iterator<Item=impl AsRef<str>>) -> usize {
    let mut seafloor = Seafloor::from(reader);
    let mut time = 0;
    loop {
        time += 1;
        let (changed, next_seafloor) = seafloor.step_forward();
        seafloor = next_seafloor;
        if !changed {
            break;
        }
    }
    time
}

#[cfg(test)]
mod tests {
    use crate::day25::puzzle::solution;
    use crate::utils::read_multiline_string;

    #[test]
    fn sample_test() {
        let input = "
            v...>>.vv>
            .vv>>.vv..
            >>.>v>...v
            >>v>>.>.v.
            v>v.vv.v..
            >.>>..v...
            .vv..>.>v.
            v.v..>>v.v
            ....v..v.>
        ";

        let answer = solution(read_multiline_string(input));
        assert_eq!(answer, 58);
    }
}
