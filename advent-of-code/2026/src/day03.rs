use std::io::{self, BufRead};

fn main() -> io::Result<()> {
    let grid_res: Result<Vec<Vec<bool>>, _> = io::stdin()
        .lock()
        .lines()
        .map(|r| r.map(|l| l.bytes().map(|b| b == b'#').collect()))
        .collect();

    let grid = grid_res?;
    let n = grid.len();
    let m = grid[0].len();
    let mut acc = 0;

    for i in 0..(n - 1) {
        for j in 0..(m - 1) {
            if !grid[i][j] {
                continue;
            }
            for k in 1..((n - i).min(m - j)) {
                if [(1, 1), (1, 0), (0, 1)]
                    .iter()
                    .copied()
                    .all(|(l, r)| grid[i + (l * k)][j + (r * k)])
                {
                    acc += 1;
                }
            }
        }
    }
    println!("Result: {}", acc);

    Ok(())
}
