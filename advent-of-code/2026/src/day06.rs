use std::{
    collections::{HashMap, VecDeque},
    io::stdin,
};

const FIRST_SEP: &str = "-";
const SECOND_SEP: &str = ",";

fn main() {
    let initial_graph: HashMap<_, _> = stdin().lines().map(|s| (parse_line(&s.unwrap()))).collect();
    let nodes = *initial_graph
        .keys()
        .chain(initial_graph.values().flatten())
        .max()
        .unwrap();

    let square_size = nodes.isqrt();
    let dist_from_corner_to_mid = square_size - 1;
    assert_eq!(square_size * square_size, nodes);
    assert_eq!(square_size % 2, 1);

    println!("Sqare size: {}", square_size);

    // For some reason my input's edge IDs are sequential from 1..1800, however at the final
    // number is 2026 instead of 1801 (why?) so this technicly doesn't work. Instead of fixing the
    // code i just s/2026/1801/g my input
    let mut graph = vec![Vec::new(); nodes];
    for (v1, e) in initial_graph {
        for v2 in e {
            graph[v1 - 1].push(v2 - 1);
            graph[v2 - 1].push(v1 - 1);
        }
    }

    let corners: Vec<usize> = graph
        .iter()
        .enumerate()
        .filter(|(_, e)| e.len() == 2)
        .map(|(v, _)| v)
        .collect();
    assert_eq!(corners.len(), 4);

    let mut iter = corners
        .iter()
        .map(|start| min_dist_to_all(*start, &graph))
        .map(|d| {
            d.iter()
                .map(|c| *c == dist_from_corner_to_mid)
                .collect::<Vec<_>>()
        })
        .reduce(|l1, l2| l1.into_iter().zip(l2).map(|(l, r)| l && r).collect())
        .unwrap()
        .into_iter()
        .enumerate()
        .filter(|(_, is_mid)| *is_mid)
        .map(|(i, _)| i);

    let mid = iter.next().unwrap();

    // Confirm iterator only has one item
    assert!(iter.next().is_none());
    println!("Midpoint: {}", mid + 1);
}

fn parse_line(l: &str) -> (usize, Vec<usize>) {
    let idx = l.find(FIRST_SEP).unwrap();
    return (
        l[0..idx].parse().unwrap(),
        l[idx + 1..]
            .split(SECOND_SEP)
            .map(|s| s.parse().unwrap())
            .collect(),
    );
}

fn min_dist_to_all(start: usize, graph: &[Vec<usize>]) -> Vec<usize> {
    let mut q = VecDeque::from([(start, 0usize)]);
    let mut dists: Vec<usize> = vec![usize::MAX; graph.len()];
    while let Some((v, dist)) = q.pop_front() {
        if dists[v] != usize::MAX {
            continue;
        }
        dists[v] = dist;
        for e in &graph[v] {
            q.push_back((*e, dist + 1));
        }
    }
    dists
}
