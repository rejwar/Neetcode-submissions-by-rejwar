macro_rules! solve_minimize_max {
    () => {
        impl Solution {
            pub fn minimize_max(mut nums: Vec<i32>, p: i32) -> i32 {
                if p == 0 {
                    return 0;
                }
                nums.sort_unstable();
                let n = nums.len();
                let mut left = 0;
                let mut right = nums[n - 1] - nums[0];

                let can_form_pairs = |max_diff: i32| -> bool {
                    let mut count = 0;
                    let mut i = 0;
                    while i + 1 < n {
                        if nums[i + 1] - nums[i] <= max_diff {
                            count += 1;
                            if count >= p {
                                return true;
                            }
                            i += 2;
                        } else {
                            i += 1;
                        }
                    }
                    false
                };

                while left < right {
                    let mid = left + (right - left) / 2;
                    if can_form_pairs(mid) {
                        right = mid;
                    } else {
                        left = mid + 1;
                    }
                }

                left
            }
        }
    };
}

solve_minimize_max!();