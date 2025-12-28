use crate::day16::puzzle1::read_binary;

pub fn solution(reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    let bits = read_binary(reader);

    parse_packet(&bits).0
}

fn parse_packet(packet: &str) -> (usize, &str) {
    let mut packet = packet;
    let type_id = usize::from_str_radix(&packet[3..6], 2).unwrap();

    match type_id {
        4 => {
            let mut cursor = 6;
            let mut literal = String::new();
            while &packet[cursor..=cursor] == "1" {
                cursor += 5;
                literal.push_str(&packet[(cursor - 4)..cursor]);
            }
            cursor += 5;
            literal.push_str(&packet[(cursor - 4)..cursor]);
            let literal = usize::from_str_radix(&literal, 2).unwrap();
            (literal, &packet[cursor..])
        }
        type_id => {
            let mut values = vec![];
            match &packet[6..7] {
                "0" => {
                    let sub_size = usize::from_str_radix(&packet[7..22], 2).unwrap();
                    let cursor = 22 + sub_size;
                    let mut block = &packet[22..cursor];
                    while block.len() > 10 {
                        let result = parse_packet(block);
                        values.push(result.0);
                        block = result.1;
                    }
                    packet = &packet[cursor..];
                }
                "1" => {
                    let sub_number = usize::from_str_radix(&packet[7..18], 2).unwrap();
                    packet = &packet[18..];
                    for _ in 0..sub_number {
                        let result = parse_packet(packet);
                        values.push(result.0);
                        packet = result.1;
                    }
                }
                _ => panic!("invalid binary"),
            }

            let bool_to_int = |truth: bool| if truth { 1 } else { 0 };
            let literal = match type_id {
                0 => values.iter().sum(),
                1 => values.iter().product(),
                2 => *values.iter().min().unwrap(),
                3 => *values.iter().max().unwrap(),
                5 => bool_to_int(values[0] > values[1]),
                6 => bool_to_int(values[0] < values[1]),
                7 => bool_to_int(values[0] == values[1]),
                _ => panic!("invalid type_id"),
            };
            (literal, packet)
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::day16::puzzle2::solution;
    use crate::utils::read_multiline_string;

    #[test]
    fn sample_test() {
        let input = "C200B40A82";
        let answer = solution(read_multiline_string(input));
        assert_eq!(answer, 3);

        let input = "04005AC33890";
        let answer = solution(read_multiline_string(input));
        assert_eq!(answer, 54);

        let input = "880086C3E88112";
        let answer = solution(read_multiline_string(input));
        assert_eq!(answer, 7);

        let input = "CE00C43D881120";
        let answer = solution(read_multiline_string(input));
        assert_eq!(answer, 9);

        let input = "D8005AC2A8F0";
        let answer = solution(read_multiline_string(input));
        assert_eq!(answer, 1);

        let input = "F600BC2D8F";
        let answer = solution(read_multiline_string(input));
        assert_eq!(answer, 0);

        let input = "9C005AC2F8F0";
        let answer = solution(read_multiline_string(input));
        assert_eq!(answer, 0);

        let input = "9C0141080250320F1802104A08";
        let answer = solution(read_multiline_string(input));
        assert_eq!(answer, 1);
    }
}
