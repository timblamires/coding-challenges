use std::{
    collections::HashSet,
    fmt::Display,
    io::{BufRead, stdin},
    println,
};

const MAX_OPS: usize = 3;

fn main() {
    let ops: Vec<Op> = stdin()
        .lock()
        .lines()
        .next()
        .unwrap()
        .unwrap()
        .split(" ")
        .map(|s| s.into())
        .collect();

    let mut nums = HashSet::new();
    recurse(&ops, 0, 0, &mut nums, &mut Vec::new());

    println!("Distict numbers reachable: {}", nums.len());
    println!("Sum of numbers: {}", nums.iter().sum::<u32>())
}

fn recurse(ops: &[Op], d: usize, n: u32, nums: &mut HashSet<u32>, prev: &mut Vec<Op>) {
    if nums.insert(n) {
        print!("{}: ", n);
        for op in prev.iter() {
            print!("{op}");
        }
        println!()
    };
    if d == MAX_OPS {
        return;
    }
    for op in ops {
        prev.push(*op);
        recurse(ops, d + 1, op.perform(n), nums, prev);
        prev.pop();
    }
}

#[derive(Debug, Clone, Copy)]
enum Op {
    Append(u32),
    Mult(u32),
    Div(u32),
    Replace(u32, u32),
    Oct,
    Bksp,
}

impl From<&str> for Op {
    fn from(s: &str) -> Self {
        if s == "[oct]" {
            Op::Oct
        } else if s == "[bksp]" {
            Op::Bksp
        } else if s.starts_with("[*") {
            Op::Mult(s[2..(s.len() - 1)].parse().unwrap())
        } else if s.starts_with("[/") {
            Op::Div(s[2..(s.len() - 1)].parse().unwrap())
        } else if let Some(i) = s.find("->") {
            Op::Replace(
                s[1..i].parse().unwrap(),
                s[i + 2..(s.len() - 1)].parse().unwrap(),
            )
        } else {
            Op::Append(s[1..s.len() - 1].parse().unwrap())
        }
    }
}

impl Op {
    fn perform(&self, cur: u32) -> u32 {
        match self {
            Op::Append(n) => cur * 10 + n,
            Op::Mult(n) => cur * n,
            Op::Div(n) => cur / n,
            Op::Replace(find, replace) => {
                // Zero is a special little butterfly
                if cur == 0 && *find == 0 {
                    return *replace;
                }
                let mut base = 1;
                let mut res = 0;
                let mut n = cur;
                while n > 0 {
                    let digit = n % 10;
                    let mapped_digit = if digit == *find { *replace } else { digit };
                    res += mapped_digit * base;
                    n /= 10;
                    base *= 10;
                }
                res
            }
            Op::Oct => {
                let mut base = 1;
                let mut res = 0;
                let mut n = cur;
                while n > 0 {
                    res += (n & 0b111) * base;
                    n >>= 3;
                    base *= 10;
                }
                res
            }
            Op::Bksp => cur / 10,
        }
    }
}
impl Display for Op {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Op::Append(n) => write!(f, "[{n}]"),
            Op::Mult(n) => write!(f, "[*{n}]"),
            Op::Div(n) => write!(f, "[/{n}]"),
            Op::Replace(l, r) => write!(f, "[{l}->{r}]"),
            Op::Oct => write!(f, "[oct]"),
            Op::Bksp => write!(f, "[bksp]"),
        }
    }
}
