struct Solution;
impl Solution {
    pub fn reverse_parentheses(s: String) -> String {
        String::from_iter(reverse_paren(s.as_bytes(), false))
    }
}

fn reverse_paren(s: &[u8], flip: bool) -> Box<dyn Iterator<Item = u8>> {
    let paren = s.iter().find(|c| **c == b'(');

    todo!()
}
