use std::{collections::HashMap, io, ops::Add, sync::LazyLock};

use regex::Regex;

static IS_AT_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([^ ]+) is at (\d+),(\d+)$").unwrap());

static IS_REL_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([^ ]+) is (\+|-)(\d+),(\+|-)(\d+) from ([^ ]+)$").unwrap());

static BETWEEN_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([^ ]+) is between ([^ ]+) and ([^ ]+)$").unwrap());

const TARGET: &str = "SHOVEL";

fn main() -> io::Result<()> {
    let input = io::read_to_string(io::stdin())?;
    let mut nodes: HashMap<_, (_, Option<Point>)> = input
        .lines()
        .map(parse)
        .map(|(key, pos)| (key, (pos, None)))
        .collect();

    let point = locate(TARGET, &mut nodes);
    println!("Point \"{}\", located at {},{}", TARGET, point.0, point.1);
    Ok(())
}

fn locate<'a>(
    key: &'a str,
    nodes: &mut HashMap<&'a str, (NodePostion<'a>, Option<Point>)>,
) -> Point {
    let (node_pos, point_opt) = nodes[key];
    if let Some(point) = point_opt {
        return point;
    }

    let resolved_point = match node_pos {
        NodePostion::Fixed { point } => point,
        NodePostion::Relative { base, offset } => locate(base, nodes) + offset,
        NodePostion::Between { node_1, node_2 } => {
            (locate(node_1, nodes) + locate(node_2, nodes)).half()
        }
    };
    nodes.insert(key, (node_pos, Some(resolved_point)));
    resolved_point
}

#[derive(Clone, Copy)]
struct Point(i64, i64);
impl Add for Point {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Point(self.0 + rhs.0, self.1 + rhs.1)
    }
}
impl Point {
    fn half(&self) -> Self {
        Point(self.0 / 2, self.1 / 2)
    }
}

#[derive(Clone, Copy)]
enum NodePostion<'a> {
    Fixed { point: Point },
    Relative { base: &'a str, offset: Point },
    Between { node_1: &'a str, node_2: &'a str },
}

fn parse<'a>(line: &'a str) -> (&'a str, NodePostion<'a>) {
    if let Some(m) = IS_AT_REGEX.captures(line) {
        let key = m.get(1).unwrap().as_str();
        let point = Point(
            parse_point("+", m.get(2).unwrap().as_str()),
            parse_point("+", m.get(3).unwrap().as_str()),
        );
        (key, NodePostion::Fixed { point })
    } else if let Some(m) = IS_REL_REGEX.captures(line) {
        let key = m.get(1).unwrap().as_str();
        let offset = Point(
            parse_point(m.get(2).unwrap().as_str(), m.get(3).unwrap().as_str()),
            parse_point(m.get(4).unwrap().as_str(), m.get(5).unwrap().as_str()),
        );
        let base = m.get(6).unwrap().as_str();
        (key, NodePostion::Relative { base, offset })
    } else if let Some(m) = BETWEEN_REGEX.captures(line) {
        let key = m.get(1).unwrap().as_str();
        let node_1 = m.get(2).unwrap().as_str();
        let node_2 = m.get(3).unwrap().as_str();
        (key, NodePostion::Between { node_1, node_2 })
    } else {
        panic!("Line doesn't match expect pattern: \"{}\"", line);
    }
}
fn parse_point(sign: &str, n: &str) -> i64 {
    assert!(sign == "+" || sign == "-", "Unexpected sign: {}", sign);
    let sign = if sign == "+" { 1 } else { -1 };
    sign * n.parse::<i64>().unwrap()
}
