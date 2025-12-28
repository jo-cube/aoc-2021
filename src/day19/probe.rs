use std::cmp::{max, min};
use std::collections::{HashMap, HashSet};
use std::ops::{Add, Sub};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct Position(isize, isize, isize);

#[derive(Debug, Clone)]
struct Translation {
    offset: Position,
}

#[derive(Debug, Clone)]
struct Scanner {
    translation: Option<Translation>,
    beacons: Vec<Position>,
}

#[derive(Debug, Clone)]
pub(super) struct Probe {
    scanners: Vec<Option<Scanner>>,
}

impl From<&str> for Position {
    fn from(value: &str) -> Self {
        let mut points = value
            .split(",")
            .map(str::parse::<isize>)
            .map(Result::unwrap);
        let (x, y, z) = (
            points.next().unwrap(),
            points.next().unwrap(),
            points.next().unwrap(),
        );
        Self(x, y, z)
    }
}

impl Add for Position {
    type Output = Position;

    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0, self.1 + rhs.1, self.2 + rhs.2)
    }
}

impl Sub for Position {
    type Output = Position;

    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0 - rhs.0, self.1 - rhs.1, self.2 - rhs.2)
    }
}

impl Position {
    fn orientation(&self, mode: usize) -> Self {
        let Self(x, y, z) = *self;
        let (i, j, k) = ((mode >> 0) & 1, (mode >> 1) & 1, (mode >> 2) & 1);
        let (i, j, k) = (i as isize, j as isize, k as isize);
        let (i, j, k) = (2 * i - 1, 2 * j - 1, 2 * k - 1);
        let (p, q, r) = (i * x, j * y, k * z);
        let (p, q, r) = match mode >> 3 {
            0 => (p, q, r),
            1 => (r, p, q),
            2 => (q, r, p),
            3 => (p, r, q),
            4 => (r, q, p),
            5 => (q, p, r),
            _ => panic!("invalid orientation"),
        };
        Position(p, q, r)
    }

    fn square_distance(&self, other: &Self) -> isize {
        let Position(a, b, c) = *self;
        let Position(d, e, f) = *other;
        (a - d).pow(2) + (b - e).pow(2) + (c - f).pow(2)
    }

    fn manhattan_distance(&self, other: &Self) -> usize {
        let Position(a, b, c) = *self;
        let Position(d, e, f) = *other;
        ((a - d).abs() + (b - e).abs() + (c - f).abs()) as usize
    }
}

impl Scanner {
    fn translate(&self, mode: usize, offset: Position) -> Self {
        let beacons: Vec<_> = self
            .beacons
            .iter()
            .map(|b| b.orientation(mode) + offset)
            .collect();
        Self {
            translation: Some(Translation { offset }),
            beacons,
        }
    }

    fn try_collimation_for_point(
        &self,
        other: &Self,
        mode: usize,
        offset: Position,
    ) -> Option<Self> {
        let mut set = HashSet::new();
        let other = other.translate(mode, offset);
        for beacon in self.beacons.iter().copied() {
            set.insert(beacon);
        }
        for beacon in other.beacons.iter().copied() {
            set.insert(beacon);
        }
        if set.len() <= (self.beacons.len() + other.beacons.len() - 12) {
            Some(other)
        } else {
            None
        }
    }

    fn try_collimation(&self, other: &Self) -> Option<Self> {
        for b1 in &self.beacons {
            for mode in 0..48 {
                for b2 in other.beacons.iter().map(|b| b.orientation(mode)) {
                    let offset = *b1 - b2;
                    if let some @ Some(_) = self.try_collimation_for_point(other, mode, offset) {
                        return some;
                    }
                }
            }
        }
        println!("nope");
        None
    }
}

impl Probe {
    fn build_heuristics_graph(&self) -> Vec<Vec<usize>> {
        let mut heuristics = Vec::new();
        for s in self.scanners.iter().flatten() {
            let mut map = HashMap::new();
            for i in 0..s.beacons.len() {
                for j in (i + 1)..s.beacons.len() {
                    let (b1, b2) = (&s.beacons[i], &s.beacons[j]);
                    let dist = b1.square_distance(b2);
                    let count = *map.get(&dist).unwrap_or(&0) + 1;
                    map.insert(dist, count);
                }
            }
            heuristics.push(map);
        }

        let mut graph = Vec::new();
        for i in 0..self.scanners.len() {
            let mut edges = Vec::new();
            let h1 = heuristics.get(i).unwrap();
            for j in 0..self.scanners.len() {
                if i == j {
                    continue;
                }
                let h2 = heuristics.get(j).unwrap();
                let mut count = 0;
                for (dist, c1) in h1 {
                    let c2 = h2.get(dist).unwrap_or(&0);
                    count += min(*c1, *c2);
                }
                if count >= 66 {
                    edges.push(j);
                }
            }
            graph.push(edges);
        }

        graph
    }

    fn reduce(&mut self) {
        let graph = self.build_heuristics_graph();
        let mut stack = vec![0];
        let mut visited = HashSet::<usize>::new();
        let mut translated = HashSet::<usize>::new();
        while stack.len() > 0 {
            let src = stack.pop().unwrap();
            if visited.contains(&src) {
                continue;
            }
            let s1 = self.scanners[src].take().unwrap();
            for dest in graph[src].iter().copied() {
                if translated.contains(&dest) {
                    continue;
                }
                let s2 = self.scanners[dest].take().unwrap();
                if let Some(scan) = s1.try_collimation(&s2) {
                    stack.push(dest);
                    translated.insert(dest);
                    self.scanners[dest] = Some(scan);
                } else {
                    self.scanners[dest] = Some(s2);
                }
            }
            self.scanners[src] = Some(s1);
            visited.insert(src);
        }
        assert_eq!(visited.len(), self.scanners.len(), "irreducible graph");
    }

    pub fn unique_beacons(&self) -> Vec<Position> {
        self.scanners
            .iter()
            .flat_map(|scanner| &scanner.as_ref().unwrap().beacons)
            .copied()
            .collect::<HashSet<_>>()
            .iter()
            .copied()
            .collect()
    }

    pub fn manhattan_width(&self) -> usize {
        let mut result = 0;
        for s1 in &self.scanners {
            for s2 in &self.scanners {
                let t1 = &s1.as_ref().unwrap().translation.as_ref().unwrap().offset;
                let t2 = &s2.as_ref().unwrap().translation.as_ref().unwrap().offset;
                let distance = t1.manhattan_distance(&t2);
                result = max(result, distance);
            }
        }
        result
    }
}

pub(super) fn read_probe(reader: impl Iterator<Item = impl AsRef<str>>) -> Probe {
    let mut scanners = Vec::new();
    for line in reader {
        let line = line.as_ref();
        if line.contains("scanner") {
            let scan = Scanner {
                translation: None,
                beacons: Vec::new(),
            };
            scanners.push(Some(scan));
        } else if !line.is_empty() {
            let position = line.into();
            let scan = scanners.last_mut().unwrap().as_mut();
            scan.unwrap().beacons.push(position);
        }
    }
    let origin = scanners.first_mut().unwrap().as_mut();
    origin.unwrap().translation = Some(Translation {
        offset: Position(0, 0, 0),
    });
    let mut probe = Probe { scanners };
    probe.reduce();
    probe
}
