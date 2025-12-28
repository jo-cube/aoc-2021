use std::cmp::{max, min};

pub type IRange = (isize, isize);

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct Cuboid(pub IRange, pub IRange, pub IRange);

#[derive(Debug, Clone)]
pub struct Step(pub bool, pub Cuboid);

impl Cuboid {
    fn size(&self) -> isize {
        let Cuboid((x1, x2), (y1, y2), (z1, z2)) = *self;
        (x2 - x1) * (y2 - y1) * (z2 - z1)
    }

    pub fn intersection(&self, other: &Self) -> Option<Self> {
        let int = |(x1, x2), (y1, y2)| {
            if x1 < y2 && y1 < x2 {
                Some((max(x1, y1), min(x2, y2)))
            } else {
                None
            }
        };
        match (
            int(self.0, other.0),
            int(self.1, other.1),
            int(self.2, other.2),
        ) {
            (Some(x), Some(y), Some(z)) => Some(Self(x, y, z)),
            _ => None,
        }
    }
}

impl From<&str> for Step {
    fn from(value: &str) -> Self {
        let (flag, cuboid) = value.split_once(" ").unwrap();
        let flag = flag == "on";
        let mut axes = cuboid
            .split(",")
            .map(|axis| axis.split_once("=").unwrap().1)
            .map(|axis| axis.split_once("..").unwrap())
            .map(|(p1, p2)| {
                (
                    p1.parse::<isize>().unwrap(),
                    p2.parse::<isize>().unwrap() + 1,
                )
            });

        let cuboid = Cuboid(
            axes.next().unwrap(),
            axes.next().unwrap(),
            axes.next().unwrap(),
        );
        Self(flag, cuboid)
    }
}

pub fn execute(steps: &Vec<Step>) -> Vec<(isize, Cuboid)> {
    let mut list: Vec<(isize, Cuboid)> = vec![];
    for Step(state, c1) in steps {
        let intersections = list
            .iter()
            .map(|(sign, c2)| (-1 * sign, c1.intersection(c2)))
            .filter(|(_, c2)| c2.is_some())
            .map(|(sign, c2)| (sign, c2.unwrap()))
            .collect::<Vec<_>>();

        list.extend(intersections);

        if *state {
            list.push((1, c1.clone()));
        }
    }
    list
}

pub fn calculate(steps: &Vec<Step>) -> usize {
    execute(steps)
        .into_iter()
        .map(|(sign, cuboid)| sign * cuboid.size())
        .sum::<isize>() as usize
}
