macro_rules! count_pairs {
    ($words:expr) => {{
        let words = $words;
        let mut next: std::collections::HashMap<u64, u32> = std::collections::HashMap::new();
        let mut count: Vec<u32> = vec![0];
        let mut total: i64 = 0;

        for w in words.iter() {
            let b = w.as_bytes();
            let m = b.len();
            let mut cur: u32 = 0;

            for i in 0..m {
                let key = ((cur as u64) << 16)
                    | ((b[i] as u64) << 8)
                    | (b[m - 1 - i] as u64);
                let next_id = count.len() as u32;
                let entry = next.entry(key).or_insert(next_id);
                cur = *entry;
                if cur == next_id {
                    count.push(0);
                } else {
                    total += count[cur as usize] as i64;
                }
            }

            count[cur as usize] += 1;
        }

        total
    }};
}

impl Solution {
    pub fn count_prefix_suffix_pairs(words: Vec<String>) -> i64 {
        count_pairs!(&words)
    }
}