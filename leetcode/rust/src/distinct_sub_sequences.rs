struct Solution;

use std::collections::HashMap;
impl Solution {
    pub fn num_distinct(s: String, t: String) -> i32 {
        num_distinct_cached(&s, &t, &mut HashMap::default())
    }
}
fn num_distinct_cached<'a>(
    s: &'a str,
    t: &'a str,
    cache: &mut HashMap<(&'a str, &'a str), i32>,
) -> i32 {
    let key = (s, t);
    match cache.get(&key) {
        Some(n) => *n,
        None => {
            let target_char = match t.chars().next() {
                Some(c) => c,
                None => return 1,
            };
            let source_char = match s.chars().next() {
                Some(c) => c,
                None => return 0,
            };
            let v = (if target_char == source_char {
                num_distinct_cached(&s[1..], &t[1..], cache)
            } else {
                0
            }) + num_distinct_cached(&s[1..], t, cache);
            cache.insert(key, v);
            v
        }
    }
}
