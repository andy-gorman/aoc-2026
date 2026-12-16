use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;

//#[derive(Default)]
//struct Node {
//    coord: (u32, u32),
//    neighbors: HashSet<i32>,
//}

type Graph = HashMap<i32, HashSet<i32>>;

pub fn part1(input: &str) -> usize {
    let graph = parse(input);
    let mut visited: HashSet<i32> = HashSet::new();
    let mut q: VecDeque<i32> = VecDeque::new();

    for (&node, neighbors) in &graph {
        if neighbors.len() < 4 {
            q.push_back(node);
            visited.insert(node);
        }
    }

    let mut last: i32 = -1;
    while let Some(cur) = q.pop_front() {
        last = cur;
        for &neighbor in &graph[&cur] {
            if !visited.contains(&neighbor) {
                visited.insert(neighbor);
                q.push_back(neighbor);
            }
        }
    }
    last as usize
}

pub fn part2(input: &str) -> usize {
    let graph = parse(input);
    let mut visited: HashSet<i32> = HashSet::new();
    let mut q: VecDeque<i32> = VecDeque::new();
    let coords = HashMap::from([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]);

    for (&node, neighbors) in &graph {
        if neighbors.len() < 4 {
            q.push_back(node);
            visited.insert(node);
        }
    }

    let mut last: i32 = -1;
    while let Some(cur) = q.pop_front() {
        last = cur;
        for &neighbor in &graph[&cur] {
            if !visited.contains(&neighbor) {
                visited.insert(neighbor);
                q.push_back(neighbor);
            }
        }
    }
    last as usize
}

fn parse(input: &str) -> Graph {
    let mut graph = Graph::new();
    for line in input.lines() {
        let (node, rest) = line.split_once('-').unwrap();
        let node: i32 = node.parse().unwrap();
        for neighbor in rest.split(',').map(|n| n.parse::<i32>().unwrap()) {
            graph.entry(node).or_default().insert(neighbor);
            graph.entry(neighbor).or_default().insert(node);
        }
    }
    graph
}

fn bfs_with_path(seek: i32, current: i32, graph: &Graph, visited: &HashSet<i32>) {


}
