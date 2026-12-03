use std::{
    collections::HashMap,
    io::{self, BufRead},
    ops::Mul,
};
const SELECT_TOP_N: usize = 3;

fn main() -> io::Result<()> {
    let stdin = io::stdin().lock();
    let mut histogram: HashMap<u32, u32> = HashMap::new();
    for line in stdin.lines() {
        let line = line?;
        let n: u32 = line.parse().unwrap();
        *histogram.entry(n).or_default() += 1
    }
    let mut histogram_vector: Vec<_> = histogram.iter().map(|(num, freq)| (*freq, *num)).collect();
    let unique_keys = histogram_vector.len();
    let (_, _, top) = histogram_vector.select_nth_unstable(unique_keys - SELECT_TOP_N - 1);
    println!("Top {} elements: {:?}", SELECT_TOP_N, top);
    let result = top.iter().map(|(_, num)| *num).fold(1, Mul::mul);
    println!("Result: {}", result);
    Ok(())
}
