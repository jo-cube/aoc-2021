use std::cmp::Ordering;
use std::collections::BinaryHeap;

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
struct State {
    cost: usize,
    position: (usize, usize),
}

impl State {
    fn new(cost: usize, position: (usize, usize)) -> Self {
        State { cost, position }
    }
}

impl PartialOrd<Self> for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .cmp(&self.cost)
            .then_with(|| self.position.cmp(&other.position))
    }
}

pub(super) fn shortest_path(
    start: (usize, usize),
    end: (usize, usize),
    dimensions: (usize, usize),
    weight: &dyn Fn(usize, usize) -> usize,
) -> Option<usize> {
    let (h, b) = (dimensions.0 as isize, dimensions.1 as isize);
    let mut dist = (0..h)
        .map(|_| (0..b).map(|_| usize::MAX).collect::<Box<[usize]>>())
        .collect::<Box<[Box<[usize]>]>>();

    let mut heap = BinaryHeap::new();
    dist[start.0][start.1] = 0;
    heap.push(State::new(0, start));

    while let Some(State { cost, position }) = heap.pop() {
        if position == end {
            return Some(cost);
        }
        if cost > dist[position.0][position.1] {
            continue;
        }
        let (i, j) = (position.0 as isize, position.1 as isize);

        [(i - 1, j), (i, j - 1), (i + 1, j), (i, j + 1)]
            .iter()
            .filter(|(x, y)| *x >= 0 && *y >= 0 && *x < h && *y < b)
            .map(|(x, y)| (*x as usize, *y as usize))
            .map(|(x, y)| ((x, y), cost + weight(x, y)))
            .for_each(|((x, y), cost)| {
                if cost < dist[x][y] {
                    dist[x][y] = cost;
                    heap.push(State::new(cost, (x, y)));
                }
            });
    }

    None
}
