use core::num;

struct Solution;
impl Solution {
    pub fn first_stable_index(nums: Vec<i32>, k: i32) -> i32 {
        let n = nums.len();
        let mut min_at_i = nums
            .iter()
            .rev()
            .copied()
            .fold(Vec::with_capacity(n), |mut v, n| {
                v.push(n.min(v.last().copied().unwrap_or(i32::MIN)));
                v
            });
        min_at_i.reverse();

        nums.iter()
            .copied()
            .scan(i32::MAX, |prev_max, new| {
                *prev_max = new.max(*prev_max);
                Some(*prev_max)
            })
            .enumerate()
            .filter(|(i, m)| *m - min_at_i[*i] < k)
            .map(|(i, _)| i)
            .next()
            .map(|n| n as i32)
            .unwrap_or(-1)
    }
}
