use crate::day23::amphipod::{Amphipod, State};
use std::collections::{BinaryHeap, HashMap};

pub fn solution<const N: usize>(reader: impl Iterator<Item=impl AsRef<str>>) -> usize {
    match N {
        2 => calculate_least_energy(State::<2>::parse(reader)).unwrap(),
        4 => calculate_least_energy(State::<4>::parse(reader)).unwrap(),
        _ => unimplemented!()
    }
}

fn calculate_least_energy<const N: usize>(initial_state: State<N>) -> Option<usize> {
    let mut heap = BinaryHeap::new();
    let mut visited = HashMap::new();

    heap.push(initial_state.clone());
    visited.insert((initial_state.hallway, initial_state.rooms.clone()), 0);

    while let Some(current) = heap.pop() {
        if current.is_solved() {
            return Some(current.cost);
        }

        let key = (current.hallway, current.rooms.clone());
        if let Some(&prev_cost) = visited.get(&key) {
            if current.cost > prev_cost {
                continue;
            }
        }

        for next_state in current.get_next_states() {
            let key = (next_state.hallway, next_state.rooms.clone());
            let entry = visited.entry(key).or_insert(usize::MAX);
            if next_state.cost < *entry {
                *entry = next_state.cost;
                heap.push(next_state);
            }
        }
    }

    None
}

impl State<2> {
    fn parse(reader: impl Iterator<Item=impl AsRef<str>>) -> Self {
        let lines: Vec<String> = reader.map(|it| it.as_ref().to_owned()).collect();

        let indices = [3, 5, 7, 9];
        let mut rooms: [Vec<Amphipod>; 4] = Default::default();

        for (room_idx, &char_idx) in indices.iter().enumerate() {
            let to_amp = |b: u8| -> Amphipod {
                match b {
                    b'A' => 0,
                    b'B' => 1,
                    b'C' => 2,
                    b'D' => 3,
                    _ => panic!("invalid amphipod character"),
                }
            };

            let top = to_amp(lines[2].as_bytes()[char_idx]);
            let bottom = to_amp(lines[3].as_bytes()[char_idx]);

            rooms[room_idx] = vec![bottom, top];
        }

        State {
            hallway: [None; 11],
            rooms,
            cost: 0,
        }
    }

    fn unfold(&self) -> State<4> {
        let mut new_rooms: [Vec<Amphipod>; 4] = Default::default();

        let inserts = [
            (3, 3),
            (1, 2),
            (0, 1),
            (2, 0),
        ];

        for i in 0..4 {
            let old_bottom = self.rooms[i][0];
            let old_top = self.rooms[i][1];
            let (new_lower, new_upper) = inserts[i];

            new_rooms[i] = vec![old_bottom, new_lower, new_upper, old_top];
        }

        State {
            hallway: [None; 11],
            rooms: new_rooms,
            cost: 0,
        }
    }
}

impl State<4> {
    fn parse(reader: impl Iterator<Item=impl AsRef<str>>) -> State<4> {
        State::<2>::parse(reader).unfold()
    }
}

#[cfg(test)]
mod tests {
    use crate::day23::puzzle::solution;
    use crate::utils::read_multiline_string;

    #[test]
    fn sample_test() {
        let input = "
            #############
            #...........#
            ###B#C#B#D###
            __#A#D#C#A#__
            __#########__
        ";

        let answer = solution::<2>(read_multiline_string(input));
        assert_eq!(answer, 12521);
    }
}
