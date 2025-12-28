use std::cmp::PartialEq;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Spot {
    East,
    South,
    Empty,
}

#[derive(Clone, Eq, PartialEq)]
pub struct Seafloor {
    pub height: usize,
    pub width: usize,
    pub map: Vec<Vec<Spot>>,
}

impl From<u8> for Spot {
    fn from(value: u8) -> Self {
        match value {
            b'>' => Spot::East,
            b'v' => Spot::South,
            b'.' => Spot::Empty,
            _ => panic!("invalid character"),
        }
    }
}

impl Seafloor {
    pub fn from(reader: impl Iterator<Item=impl AsRef<str>>) -> Self {
        let parse_line = |line: &str| -> Vec<Spot> {
            line.as_bytes().iter().map(|it| Spot::from(*it)).collect()
        };
        let map: Vec<Vec<Spot>> = reader.map(|line| parse_line(line.as_ref())).collect();

        Seafloor {
            height: map.len(),
            width: map[0].len(),
            map,
        }
    }

    pub fn step_forward(&self) -> (bool, Self) {
        let mut changed = false;
        let (height, width) = (self.height, self.width);
        let mut map = vec![vec![Spot::Empty; width]; height];
        for i in 0..height {
            for j in 0..width {
                let prev_spot = self.map[i][j];
                match prev_spot {
                    Spot::East => {
                        let next = (j + 1) % width;
                        if self.map[i][next] == Spot::Empty {
                            map[i][next] = Spot::East;
                            changed = true;
                        } else {
                            map[i][j] = Spot::East;
                        }
                    }
                    _ => {}
                }
            }
        }
        for i in 0..height {
            for j in 0..width {
                let prev_spot = self.map[i][j];
                match prev_spot {
                    Spot::South => {
                        let next = (i + 1) % height;
                        if self.map[next][j] == Spot::Empty && map[next][j] == Spot::Empty {
                            map[next][j] = Spot::South;
                            changed = true;
                        } else if self.map[next][j] == Spot::East && map[next][j] == Spot::Empty {
                            map[next][j] = Spot::South;
                            changed = true;
                        } else {
                            map[i][j] = Spot::South;
                        }
                    }
                    _ => {}
                }
            }
        }

        (changed, Self { height, width, map })
    }
}
