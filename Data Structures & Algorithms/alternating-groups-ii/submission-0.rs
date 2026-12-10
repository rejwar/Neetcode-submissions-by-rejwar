impl Solution {
    pub fn number_of_alternating_groups(colors: Vec<i32>, k: i32) -> i32 {
        let n = colors.len();
        let k = k as usize;
        let mut count = 0;
        let mut alternating_len = 1;

        for i in 1..(n + k - 1) {
            if colors[i % n] != colors[(i - 1) % n] {
                alternating_len += 1;
            } else {
                alternating_len = 1;
            }

            if alternating_len >= k {
                count += 1;
            }
        }

        count
    }
}