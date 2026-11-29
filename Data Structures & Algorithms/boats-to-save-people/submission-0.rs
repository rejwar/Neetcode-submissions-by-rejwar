macro_rules! num_rescue_boats {
    ($people:expr, $limit:expr) => {{
        let mut people = $people;
        people.sort_unstable();
        let mut left = 0usize;
        let mut right = people.len();
        let mut boats = 0;

        while left < right {
            if left + 1 < right && people[left] + people[right - 1] <= $limit {
                left += 1;
            }
            right -= 1;
            boats += 1;
        }

        boats
    }};
}

impl Solution {
    pub fn num_rescue_boats(people: Vec<i32>, limit: i32) -> i32 {
        num_rescue_boats!(people, limit)
    }
}