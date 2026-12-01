impl Solution {
    pub fn min_cost(colors: String, needed_time: Vec<i32>) -> i32 {
        let bytes = colors.as_bytes();
        let mut total_time = 0;
        let mut max_time = 0;

        for i in 0..bytes.len() {
            if i > 0 && bytes[i] != bytes[i - 1] {
                max_time = 0;
            }
            total_time += needed_time[i].min(max_time);
            max_time = max_time.max(needed_time[i]);
        }

        total_time
    }
}