use std::collections::HashMap;

impl Solution {
    pub fn total_fruit(fruits: Vec<i32>) -> i32 {
        let mut counts: HashMap<i32, usize> = HashMap::new();
        let mut left = 0usize;
        let mut best = 0usize;

        for (right, &fruit) in fruits.iter().enumerate() {
            *counts.entry(fruit).or_insert(0) += 1;

            while counts.len() > 2 {
                let out = fruits[left];
                if let Some(c) = counts.get_mut(&out) {
                    *c -= 1;
                    if *c == 0 {
                        counts.remove(&out);
                    }
                }
                left += 1;
            }

            best = best.max(right - left + 1);
        }

        best as i32
    }
}