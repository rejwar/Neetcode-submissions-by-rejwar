macro_rules! bag_of_tokens_score {
    ($tokens:expr, $power:expr) => {{
        let mut tokens = $tokens;
        let mut power = $power;
        tokens.sort_unstable();
        let (mut l, mut r) = (0usize, tokens.len());
        let (mut score, mut max_score) = (0, 0);

        while l < r {
            if power >= tokens[l] {
                power -= tokens[l];
                score += 1;
                l += 1;
                if score > max_score {
                    max_score = score;
                }
            } else if score > 0 {
                r -= 1;
                power += tokens[r];
                score -= 1;
            } else {
                break;
            }
        }
        max_score
    }};
}

impl Solution {
    pub fn bag_of_tokens_score(tokens: Vec<i32>, power: i32) -> i32 {
        bag_of_tokens_score!(tokens, power)
    }
}