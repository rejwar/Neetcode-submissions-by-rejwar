macro_rules! find_unsorted {
    ($nums:expr) => {{
        let n = $nums.len();
        let mut max_val = i32::MIN;
        let mut right = 0usize;
        for i in 0..n {
            if $nums[i] < max_val {
                right = i;
            } else {
                max_val = $nums[i];
            }
        }
        let mut min_val = i32::MAX;
        let mut left = n;
        for i in (0..n).rev() {
            if $nums[i] > min_val {
                left = i;
            } else {
                min_val = $nums[i];
            }
        }
        if right <= left {
            0
        } else {
            (right - left + 1) as i32
        }
    }};
}

impl Solution {
    pub fn find_unsorted_subarray(nums: Vec<i32>) -> i32 {
        find_unsorted!(nums)
    }
}