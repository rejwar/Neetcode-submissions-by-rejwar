macro_rules! define_find_lucky {
    ($fn_name:ident) => {
        impl Solution {
            pub fn $fn_name(arr: Vec<i32>) -> i32 {
                let mut freq = [0; 501];
                for &num in &arr {
                    freq[num as usize] += 1;
                }

                (1..=500)
                    .rev()
                    .find(|&x| freq[x] == x as i32)
                    .map_or(-1, |x| x as i32)
            }
        }
    };
}

define_find_lucky!(find_lucky);