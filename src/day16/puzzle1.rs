pub fn solution(reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    let bits = read_binary(reader);

    parse_packet(&bits, None).0
}

pub(super) fn read_binary(mut reader: impl Iterator<Item = impl AsRef<str>>) -> String {
    let hex = reader.next().unwrap().as_ref().to_string();
    hex.chars()
        .map(|ch| format!("{:0>4b}", ch.to_digit(16).unwrap()))
        .collect()
}

fn parse_packet(packet: &str, number: Option<usize>) -> (usize, &str) {
    let mut packet = packet;

    let mut count = 0;
    let mut version_sum = 0;
    while packet.len() > 10 && count < number.unwrap_or(usize::MAX) {
        count += 1;
        let version = usize::from_str_radix(&packet[..3], 2).unwrap();
        let type_id = usize::from_str_radix(&packet[3..6], 2).unwrap();

        version_sum += match type_id {
            4 => {
                let mut cursor = 6;
                while &packet[cursor..=cursor] == "1" {
                    cursor += 5;
                }
                cursor += 5;
                packet = &packet[cursor..];
                version
            }
            _ => match &packet[6..7] {
                "0" => {
                    let sub_size = usize::from_str_radix(&packet[7..22], 2).unwrap();
                    let cursor = 22 + sub_size;
                    let (version_sum, _) = parse_packet(&packet[22..cursor], None);
                    packet = &packet[cursor..];
                    version + version_sum
                }
                "1" => {
                    let sub_number = usize::from_str_radix(&packet[7..18], 2).unwrap();
                    let (version_sum, remaining) = parse_packet(&packet[18..], Some(sub_number));
                    packet = &remaining[..];
                    version + version_sum
                }
                _ => panic!("invalid binary"),
            },
        }
    }
    (version_sum, packet)
}

#[cfg(test)]
mod tests {
    use crate::day16::puzzle1::solution;
    use crate::utils::read_multiline_string;

    #[test]
    fn sample_test() {
        let input = "8A004A801A8002F478";
        let answer = solution(read_multiline_string(input));
        assert_eq!(answer, 16);

        let input = "620080001611562C8802118E34";
        let answer = solution(read_multiline_string(input));
        assert_eq!(answer, 12);

        let input = "C0015000016115A2E0802F182340";
        let answer = solution(read_multiline_string(input));
        assert_eq!(answer, 23);

        let input = "A0016C880162017C3686B18A3D4780";
        let answer = solution(read_multiline_string(input));
        assert_eq!(answer, 31);
    }
}
