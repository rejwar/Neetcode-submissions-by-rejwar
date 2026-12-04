impl Solution {
    pub fn minimum_length(s: String) -> i32 {
        let bytes = s.as_bytes();
        let mut left = 0;
        let mut right = bytes.len();

        while left + 1 < right && bytes[left] == bytes[right - 1] {
            let ch = bytes[left];
            while left < right && bytes[left] == ch {
                left += 1;
            }
            while left < right && bytes[right - 1] == ch {
                right -= 1;
            }
        }

        (right - left) as i32
    }
}