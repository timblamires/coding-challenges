use std::io::stdin;

fn main() {
    let count = stdin()
        .lines()
        .map(Result::unwrap)
        .map(|l| {
            l.split_whitespace()
                .map(|n| n.parse::<i32>().unwrap())
                .collect::<Vec<_>>()
        })
        .filter(|reports| {
            fn is_valid<I: IntoIterator<Item = i32>>(i: I) -> bool {
                let mut iter = i.into_iter();
                let first = iter.next().unwrap();
                iter.fold(Some((false, first)), |prev_state, cur_elem| {
                    let (removed_elem, prev_elem) = prev_state?;
                    let diff = cur_elem - prev_elem;
                    let in_range = diff > 0 && diff < 4;
                    if !in_range {
                        if removed_elem {
                            None
                        } else {
                            Some((true, prev_elem))
                        }
                    } else {
                        Some((removed_elem, cur_elem))
                    }
                })
                .is_some()
            }

            let iter = reports.iter().copied();
            is_valid(iter.clone()) || is_valid(iter.rev())
        })
        .count();

    println!("Result = {count}");
}
