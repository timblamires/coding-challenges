use std::io::{self, BufRead};

fn main() -> io::Result<()> {
    let grid_res: Result<Vec<Vec<bool>>, _> = io::stdin()
        .lock()
        .lines()
        .map(|r| r.map(|l| l.bytes().map(|b| b == b'#').collect()))
        .collect();

    let grid = grid_res?;
    let n = grid.len() as i32;
    let m = grid[0].len() as i32;
    let mut acc = 0;

    for x in 0..(n - 1) {
        for y in 0..(m - 1) {
            for s in 1..((n - x).min(m - y)) {
                for a in 0..s {
                    if [
                        ((0, 1), (0, 0)),  // x + a    , y
                        ((1, 0), (0, 1)),  // x + s    , y + a
                        ((1, -1), (1, 0)), // x + s - a, y + s
                        ((0, 0), (1, -1)), // x        , y + s - a
                    ]
                    .iter()
                    .copied()
                    .all(
                        |((x_base, x_adj_base), (y_base, y_adj_base)): ((i32, i32), (i32, i32))| {
                            grid[(x + (x_base * s + a * x_adj_base)) as usize]
                                [(y + (y_base * s + a * y_adj_base)) as usize]
                        },
                    ) {
                        acc += 1;
                    }
                }
            }
        }
    }
    println!("Result: {}", acc);

    Ok(())
}
