macro_rules! solve_can_change {
    ($start:expr, $target:expr) => {{
        let s = $start.as_bytes();
        let t = $target.as_bytes();
        let n = s.len();
        let mut i = 0;
        let mut j = 0;
        let mut ok = true;

        while i < n || j < n {
            while i < n && s[i] == b'_' {
                i += 1;
            }
            while j < n && t[j] == b'_' {
                j += 1;
            }

            if i == n || j == n {
                if i != j {
                    ok = false;
                }
                break;
            }

            if s[i] != t[j] {
                ok = false;
                break;
            }

            if s[i] == b'L' && i < j {
                ok = false;
                break;
            }

            if s[i] == b'R' && i > j {
                ok = false;
                break;
            }

            i += 1;
            j += 1;
        }

        ok
    }};
}

impl Solution {
    pub fn can_change(start: String, target: String) -> bool {
        solve_can_change!(start, target)
    }
}