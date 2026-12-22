macro_rules! count_pairs {
    ($words:expr) => {{
        let mut counts: std::collections::HashMap<&str, i64> = std::collections::HashMap::new();
        let mut total: i64 = 0;

        for w in $words.iter() {
            let b = w.as_bytes();
            let m = b.len();
            let mut z = vec![0usize; m];
            let (mut l, mut r) = (0usize, 0usize);

            for i in 1..m {
                if i <= r {
                    z[i] = (r - i + 1).min(z[i - l]);
                }
                while i + z[i] < m && b[z[i]] == b[i + z[i]] {
                    z[i] += 1;
                }
                if i + z[i] - 1 > r {
                    l = i;
                    r = i + z[i] - 1;
                }
            }

            for len in 1..m {
                if z[m - len] == len {
                    if let Some(&c) = counts.get(&w[..len]) {
                        total += c;
                    }
                }
            }

            if let Some(&c) = counts.get(w.as_str()) {
                total += c;
            }

            *counts.entry(w.as_str()).or_insert(0) += 1;
        }

        total
    }};
}

impl Solution {
    pub fn count_prefix_suffix_pairs(words: Vec<String>) -> i64 {
        count_pairs!(&words)
    }
}