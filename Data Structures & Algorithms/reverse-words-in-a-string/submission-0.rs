macro_rules! reverse_words {
    ($s:expr) => {{
        let s: String = $s;
        s.split_whitespace().rev().collect::<Vec<&str>>().join(" ")
    }};
}

impl Solution {
    pub fn reverse_words(s: String) -> String {
        reverse_words!(s)
    }
}