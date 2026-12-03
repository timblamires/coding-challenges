use std::{
    io::{self},
    unreachable,
};
const BASE: i32 = 6;

fn main() -> io::Result<()> {
    let mut input_bytes = io::stdin().lines().next().unwrap()?.into_bytes();
    input_bytes.sort_unstable_by_key(sort_order);

    let dist = input_bytes
        .into_iter()
        .map(normalize_char)
        .fold(0i32, |acc, n| {
            acc + (n - (acc % BASE) - 1).rem_euclid(BASE) + 1
        });
    println!("Total distance: {dist}");
    Ok(())
}

fn sort_order(c: &u8) -> i32 {
    match c {
        b'r' => 0,
        b'v' => 1,
        b'b' => 2,
        b'g' => 3,
        b'y' => 4,
        b'o' => 5,
        _ => unreachable!(),
    }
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
