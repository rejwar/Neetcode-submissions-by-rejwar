macro_rules! find_first_bad {
    ($self:expr, $n:expr) => {{
        let mut left = 1;
        let mut right = $n;
        while left < right {
            let mid = left + (right - left) / 2;
            if $self.isBadVersion(mid) {
                right = mid;
            } else {
                left = mid + 1;
            }
        }
        left
    }};
}

impl Solution {
    pub fn first_bad_version(&self, n: i32) -> i32 {
        find_first_bad!(self, n)
    }
}