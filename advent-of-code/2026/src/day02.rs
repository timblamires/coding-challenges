use std::{
    io::{self, BufRead},
    unreachable,
};
const BASE: i32 = 6;

fn main() -> io::Result<()> {
    let dist = io::stdin()
        .lock()
        .lines()
        .next()
        .unwrap()?
        .bytes()
        .map(normalize_char)
        .fold(0i32, |acc, n| {
            acc + (n - (acc % BASE) - 1).rem_euclid(BASE) + 1
        });

    println!("Total distance: {dist}");

    Ok(())
}

fn normalize_char(c: u8) -> i32 {
    match c {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    }
}
