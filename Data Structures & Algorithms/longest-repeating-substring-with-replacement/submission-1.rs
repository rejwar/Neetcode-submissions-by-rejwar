impl Solution {
    pub fn character_replacement(s: String, k: i32) -> i32 {
        let s = s.as_bytes();
        let k = k as usize;
        let mut count = [0usize; 26];
        let mut left = 0;
        let mut max_freq = 0;
        let mut res = 0;

        for right in 0..s.len() {
            let idx = (s[right] - b'A') as usize;
            count[idx] += 1;
            max_freq = max_freq.max(count[idx]);

            while (right - left + 1) - max_freq > k {
                count[(s[left] - b'A') as usize] -= 1;
                left += 1;
            }

            res = res.max(right - left + 1);
        }

        res as i32
    }
}