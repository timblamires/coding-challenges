use std::{
    collections::HashSet,
    fmt::Display,
    io::{BufRead, stdin},
    println,
};
const MAX_VALUE: u32 = 9999;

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

    let mut seen = HashSet::from([0]);
    let mut q: Vec<u32> = vec![0];
    while let Some(cur) = q.pop() {
        for op in &ops {
            let new_num = op.perform(cur);
            if new_num <= MAX_VALUE && seen.insert(new_num) {
                q.push(new_num);
            };
        }
    }

    println!("Distict numbers reachable: {}", seen.len());
    println!("Sum of numbers: {}", seen.iter().sum::<u32>())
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
        let res = match self {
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
        };

        match self {
            Op::Append(_) => debug_assert!(res > cur),
            Op::Mult(base) => debug_assert!(res > cur || cur == 0 || *base == 1),
            Op::Div(base) => debug_assert!(res < cur || cur == 0 || *base == 1),
            Op::Replace(find, replace) => {
                let prev_find_count = cur.to_string().matches(&find.to_string()).count();
                let after_find_count = res.to_string().matches(&find.to_string()).count();
                let prev_replace_count = cur.to_string().matches(&replace.to_string()).count();
                let after_replace_count = res.to_string().matches(&replace.to_string()).count();
                debug_assert_eq!(prev_find_count + prev_replace_count, after_replace_count);
                debug_assert_eq!(after_find_count, 0)
            }
            Op::Oct => debug_assert!(res >= cur),
            Op::Bksp => debug_assert!(res < cur || cur == 0),
        };
        res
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
