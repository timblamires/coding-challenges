use std::{
    collections::{HashMap, VecDeque},
    io::stdin,
};

const FIRST_SEP: &str = "-";
const SECOND_SEP: &str = ",";

const NEEDLE: usize = 1681 - 1;
const ASSUMED_MAX_GRID_SIZE: usize = 400;

fn main() {
    let initial_graph: HashMap<_, _> = stdin().lines().map(|s| (parse_line(&s.unwrap()))).collect();
    let nodes = *initial_graph
        .keys()
        .chain(initial_graph.values().flatten())
        .max()
        .unwrap();

    let square_size = nodes.isqrt();
    assert_eq!(square_size * square_size, nodes);
    assert_eq!(square_size % 2, 1);

    println!("Sqare size: {}", square_size);

    // For some reason my input's edge IDs are sequential from 1..1800, however at the final
    // number is 2026 instead of 1681 (why?) so this technicly doesn't work. Instead of fixing the
    // code i just s/2026/1801/g my input
    let mut graph = vec![Vec::new(); nodes];
    for (v1, e) in initial_graph {
        for v2 in e {
            graph[v1 - 1].push(v2 - 1);
            graph[v2 - 1].push(v1 - 1);
        }
    }

    let dists_from_needle = min_dist_to_all(NEEDLE, &graph);
    let known_points = vec![(0, (47, 30)), (1, (29, 59)), (2, (56, 35))];
    let points: Vec<_> = (0..ASSUMED_MAX_GRID_SIZE)
        .flat_map(move |i| (0..ASSUMED_MAX_GRID_SIZE).map(move |j| (i, j)))
        .filter(|candidate_pos| {
            known_points.iter().all(|(node, node_pos)| {
                point_dist(*candidate_pos, *node_pos) == dists_from_needle[*node]
            })
        })
        .collect();

    // I thought this would always be 1 point but i was wrong. I got a line of like 10 and just
    // guessed :(
    println!("Cords of 2026: {:?}", points);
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

fn point_dist((x1, y1): (usize, usize), (x2, y2): (usize, usize)) -> usize {
    x1.abs_diff(x2) + y1.abs_diff(y2)
}
