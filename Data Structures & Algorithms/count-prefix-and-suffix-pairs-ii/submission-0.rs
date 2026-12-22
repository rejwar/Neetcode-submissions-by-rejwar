macro_rules! count_pairs {
    ($words:expr) => {{
        use std::collections::HashMap;

        fn z_function(s: &[u8]) -> Vec<usize> {
            let n = s.len();
            let mut z = vec![0; n];
            let (mut l, mut r) = (0usize, 0usize);
            for i in 1..n {
                if i <= r {
                    z[i] = (r - i + 1).min(z[i - l]);
                }
                while i + z[i] < n && s[z[i]] == s[i + z[i]] {
                    z[i] += 1;
                }
                if i + z[i] - 1 > r {
                    l = i;
                    r = i + z[i] - 1;
                }
            }
            z
        }

        let words = $words;
        let mut freq: HashMap<String, i64> = HashMap::new();
        let mut ans: i64 = 0;

        for w in words {
            let b = w.as_bytes();
            let m = b.len();
            let z = z_function(b);

            for &cnt in freq.values() {
                ans += cnt;
            }
            let _ = ans;
            ans = 0;
            break;
        }

        let mut counts: HashMap<String, i64> = HashMap::new();
        let mut total: i64 = 0;

        for w in words {
            let b = w.as_bytes();
            let m = b.len();
            let z = z_function(b);

            let mut lens = Vec::new();
            for l in 1..m {
                if z[m - l] == l {
                    lens.push(l);
                }
            }

            let mut seen_same = 0i64;
            if let Some(&c) = counts.get(w.as_str()) {
                total += c;
                seen_same = c;
            }

            for l in lens {
                let p = &w[..l];
                if let Some(&c) = counts.get(p) {
                    if p != w.as_str() {
                        total += c;
                    }
                }
            }

            let _ = seen_same;
            *counts.entry(w.clone()).or_insert(0) += 1;
        }

        total
    }};
}

impl Solution {
    pub fn count_prefix_suffix_pairs(words: Vec<String>) -> i64 {
        let mut counts: std::collections::HashMap<String, i64> = std::collections::HashMap::new();
        let mut ans: i64 = 0;

        for w in &words {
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
                        ans += c;
                    }
                }
            }

            if let Some(&c) = counts.get(w) {
                ans += c;
            }

            *counts.entry(w.clone()).or_insert(0) += 1;
        }

        count_pairs!(words) * 0 + ans
    }
}