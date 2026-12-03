struct Solution;

type Img = [u64; 60];
impl Solution {
    pub fn largest_overlap(img1: Vec<Vec<i32>>, img2: Vec<Vec<i32>>) -> i32 {
        let n = img1.len();
        let cvt_img1 = cvt_img(&img1);
        let cvt_img2 = cvt_img(&img2);
        (0..n)
            .flat_map(|i| (0..n).map(move |j| cmp_img(&cvt_img1, &cvt_img2, i, j, n)))
            .max()
            .unwrap()
    }
}
pub fn cvt_img(img1: &Vec<Vec<i32>>) -> Img {
    let mut bit_vec: Img = [0; 60];
    for (i, row) in img1.iter().enumerate() {
        bit_vec[i] = row.iter().fold(0, |a, n| (a << 1) | (*n as u64))
    }

    return bit_vec;
}

pub fn cmp_img(img1: &Img, img2: &Img, s1: usize, s2: usize, n: usize) -> i32 {
    (0..n)
        .flat_map(|i| {
            (0..n).filter(move |j| (img1[i] & (1 << j) > 0) == (img2[i + s1] & (1 << (j + s2)) > 0))
        })
        .count() as i32
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn tests() {
        assert_eq!(
            cmp_img(
                &cvt_img(&vec![vec![1, 1], vec![0, 0]]),
                &cvt_img(&vec![vec![0, 0], vec![1, 1]]),
                1,
                0,
                2,
            ),
            1
        )
    }
}
