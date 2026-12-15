macro_rules! solve_max_freq {
    ($nums:expr, $k:expr) => {{
        let mut nums = $nums;
        let k = $k as i64;
        nums.sort_unstable();
        let mut left = 0usize;
        let mut sum = 0i64;
        let mut ans = 0usize;

        for right in 0..nums.len() {
            let target = nums[right] as i64;
            sum += target;
            while (right - left + 1) as i64 * target - sum > k {
                sum -= nums[left] as i64;
                left += 1;
            }
            ans = ans.max(right - left + 1);
        }

        ans as i32
    }};
}

impl Solution {
    pub fn max_frequency(nums: Vec<i32>, k: i32) -> i32 {
        solve_max_freq!(nums, k)
    }
}