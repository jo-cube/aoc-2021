use std::collections::{HashMap, HashSet};

pub(super) type Graph = HashMap<String, HashSet<String>>;

pub(super) const START: &str = "start";
pub(super) const END: &str = "end";

pub fn solution(reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    let mut graph = build_graph(reader);
    let mut visited = HashSet::new();

    dfs(&mut graph, &mut visited, START)
}

pub(super) fn build_graph(reader: impl Iterator<Item = impl AsRef<str>>) -> Graph {
    let mut graph = HashMap::new();

    for line in reader {
        let mut caves = line.as_ref().split("-");
        let (v, w) = (caves.next().unwrap(), caves.next().unwrap());
        add_edge(&mut graph, v, w);
        add_edge(&mut graph, w, v);
    }
    graph
}

fn add_edge(graph: &mut Graph, v: &str, w: &str) {
    let mut node = graph.remove(v).unwrap_or(HashSet::new());
    node.insert(w.to_string());
    graph.insert(v.to_string(), node);
}

pub(super) fn is_small_cave(cave: &str) -> bool {
    cave.chars().next().unwrap().is_lowercase()
}

fn dfs(graph: &Graph, visited: &mut HashSet<String>, node: &str) -> usize {
    if node.eq(END) {
        return 1;
    }
    if is_small_cave(node) {
        visited.insert(node.to_string());
    }

    let mut paths = 0;
    for to in graph.get(node).unwrap().iter() {
        if !visited.contains(to) {
            paths += dfs(graph, visited, to);
        }
    }

    visited.remove(node);
    paths
}

#[cfg(test)]
mod tests {
    use crate::day12::puzzle1::solution;
    use crate::utils::read_multiline_string;

    #[test]
    fn sample_test() {
        let input = "
            fs-end
            he-DX
            fs-he
            start-DX
            pj-DX
            end-zg
            zg-sl
            zg-pj
            pj-he
            RW-he
            fs-DX
            pj-RW
            zg-RW
            start-pj
            he-WI
            zg-he
            pj-fs
            start-RW
        ";

        let answer = solution(read_multiline_string(input));
        assert_eq!(answer, 226);
    }
}
