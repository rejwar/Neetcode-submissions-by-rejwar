use std::collections::HashMap;

macro_rules! update_max {
    ($target:expr, $candidate:expr) => {
        if $candidate > $target {
            $target = $candidate;
        }
    };
}

impl Solution {
    pub fn length_of_longest_substring(s: String) -> i32 {
        let mut seen = HashMap::new();
        let mut left = 0;
        let mut max_len = 0;

        for (right, ch) in s.chars().enumerate() {
            if let Some(&prev) = seen.get(&ch) {
                update_max!(left, prev + 1);
            }
            seen.insert(ch, right);
            update_max!(max_len, right - left + 1);
        }

        max_len as i32
    }
}