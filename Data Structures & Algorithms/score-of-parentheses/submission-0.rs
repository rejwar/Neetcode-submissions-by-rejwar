macro_rules! solve_parentheses {
    ($fn_name:ident) => {
        impl Solution {
            pub fn $fn_name(s: String) -> i32 {
                let mut stack = vec![0];
                for ch in s.chars() {
                    if ch == '(' {
                        stack.push(0);
                    } else {
                        let v = stack.pop().unwrap();
                        let top = stack.last_mut().unwrap();
                        *top += std::cmp::max(2 * v, 1);
                    }
                }
                stack[0]
            }
        }
    };
}

solve_parentheses!(score_of_parentheses);