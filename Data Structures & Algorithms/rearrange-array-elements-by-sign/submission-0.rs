impl Solution {
    pub fn rearrange_array(nums: Vec<i32>) -> Vec<i32> {
        let mut res = vec![0; nums.len()];
        let mut pos_idx = 0;
        let mut neg_idx = 1;

        for num in nums {
            if num > 0 {
                res[pos_idx] = num;
                pos_idx += 2;
            } else {
                res[neg_idx] = num;
                neg_idx += 2;
            }
        }

        res
    }
}