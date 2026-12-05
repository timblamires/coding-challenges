use std::io::{self, BufRead};

fn main() {
    let total_instructions: usize = min_instructions(
        io::stdin()
            .lock()
            .lines()
            .map(Result::unwrap)
            .collect::<Vec<_>>()
            .join(""),
    );

    println!("Total Instructions: {}", total_instructions);
}

fn min_instructions(s: String) -> usize {
    let n = s.len();
    for chunk_size in 1..n {
        if let Ok(_) = s.as_bytes().chunks(chunk_size).try_fold(
            vec![b'?'; chunk_size],
            |mut constraints: Vec<u8>, chunk| {
                for (constraint, new_value) in constraints.iter_mut().zip(chunk) {
                    if *new_value == b'?' {
                    } else if *constraint == b'?' {
                        *constraint = *new_value;
                    } else if constraint != new_value {
                        return Err(());
                    }
                }
                Ok(constraints)
            },
        ) {
            return chunk_size;
        }
    }

    return n;
}
