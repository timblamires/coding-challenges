use std::{
    collections::HashMap,
    io::{self, BufRead},
    ops::Mul,
};
const SELECT_BOTTOM_N: usize = 3;

fn main() -> io::Result<()> {
    let stdin = io::stdin().lock();
    let mut histogram: HashMap<u32, u32> = HashMap::new();
    for line in stdin.lines() {
        let line = line?;
        let n: u32 = line.parse().unwrap();
        *histogram.entry(n).or_default() += 1
    }
    let mut histogram_vector: Vec<_> = histogram.iter().map(|(num, freq)| (*freq, *num)).collect();
    let (bottom, _, _) = histogram_vector.select_nth_unstable(SELECT_BOTTOM_N);
    println!("Bottom {} elements: {:?}", SELECT_BOTTOM_N, bottom);
    let result = bottom.iter().map(|(_, num)| *num).fold(1, Mul::mul);
    println!("Result: {}", result);
    Ok(())
}
