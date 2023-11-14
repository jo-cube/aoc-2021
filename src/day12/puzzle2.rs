use std::collections::HashSet;

use crate::day12::puzzle1::{build_graph, is_small_cave, Graph, END, START};

pub fn solution(reader: impl Iterator<Item = impl AsRef<str>>) -> usize {
    let mut graph = build_graph(reader);
    let mut visited = HashSet::new();

    dfs(&mut graph, &mut visited, START, false)
}

fn dfs(graph: &Graph, visited: &mut HashSet<String>, node: &str, visited_twice: bool) -> usize {
    if node.eq(END) {
        return 1;
    }
    if is_small_cave(node) {
        visited.insert(node.to_string());
    }

    let mut paths = 0;
    for to in graph.get(node).unwrap().iter() {
        if !visited.contains(to) {
            paths += dfs(graph, visited, to, visited_twice);
            visited.remove(to);
        } else if !visited_twice && !START.eq(to) {
            paths += dfs(graph, visited, to, true);
        }
    }

    paths
}

#[cfg(test)]
mod tests {
    use crate::day12::puzzle2::solution;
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

        assert_eq!(answer, 3509);
    }
}
