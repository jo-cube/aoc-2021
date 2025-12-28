use std::cmp::Ordering;

pub type Amphipod = u8;

const COSTS: [usize; 4] = [1, 10, 100, 1000];
const HALLWAY_STOPS: [usize; 7] = [0, 1, 3, 5, 7, 9, 10];
const ROOM_ENTRANCES: [usize; 4] = [2, 4, 6, 8];

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct State<const N: usize> {
    pub hallway: [Option<Amphipod>; 11],
    pub rooms: [Vec<Amphipod>; 4],
    pub cost: usize,
}

impl<const N: usize> PartialOrd for State<N> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<const N: usize> Ord for State<N> {
    fn cmp(&self, other: &Self) -> Ordering {
        other.cost.cmp(&self.cost)
    }
}

impl<const N: usize> State<N> {
    pub fn is_solved(&self) -> bool {
        self.rooms.iter().enumerate().all(|(target_amp, room)| {
            room.len() == N && room.iter().all(|&it| it as usize == target_amp)
        })
    }

    pub fn is_path_clear(&self, from: usize, to: usize) -> bool {
        let (start, end) = if from < to { (from + 1, to) } else { (to, from - 1) };
        for i in start..=end {
            if self.hallway[i].is_some() {
                return false;
            }
        }
        true
    }

    pub fn get_next_states(&self) -> Vec<State<N>> {
        let mut moves = Vec::new();

        for i in 0..11 {
            if let Some(amp) = self.hallway[i] {
                let target_room_idx = amp as usize;
                let room = &self.rooms[target_room_idx];

                if room.iter().any(|&it| it != amp) {
                    continue;
                }

                let entrance = ROOM_ENTRANCES[target_room_idx];

                if !self.is_path_clear(i, entrance) {
                    continue;
                }

                let dist_hallway = if i > entrance { i - entrance } else { entrance - i };
                let dist_room = N - room.len();
                let added_cost = (dist_hallway + dist_room) * COSTS[amp as usize];

                let mut new_state = self.clone();
                new_state.hallway[i] = None;
                new_state.rooms[target_room_idx].push(amp);
                new_state.cost += added_cost;
                moves.push(new_state);
            }
        }

        for room_idx in 0..4 {
            let room = &self.rooms[room_idx];
            if room.is_empty() {
                continue;
            }

            if room.iter().all(|&it| it as usize == room_idx) {
                continue;
            }

            let amp = *room.last().unwrap();
            let entrance = ROOM_ENTRANCES[room_idx];
            let steps_out = N - (room.len() - 1);

            for &hall_idx in HALLWAY_STOPS.iter() {
                if self.is_path_clear(entrance, hall_idx) {
                    let dist_hallway = if hall_idx > entrance { hall_idx - entrance } else { entrance - hall_idx };
                    let added_cost = (steps_out + dist_hallway) * COSTS[amp as usize];

                    let mut new_state = self.clone();
                    new_state.rooms[room_idx].pop();
                    new_state.hallway[hall_idx] = Some(amp);
                    new_state.cost += added_cost;
                    moves.push(new_state);
                }
            }
        }

        moves
    }
}
