macro_rules! total_money {
    ($n:expr) => {{
        let w = $n / 7;
        let r = $n % 7;
        w * 28 + 7 * w * (w - 1) / 2 + r * (2 * w + r + 1) / 2
    }};
}

impl Solution {
    pub fn total_money(n: i32) -> i32 {
        total_money!(n)
    }
}