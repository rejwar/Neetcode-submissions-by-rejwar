macro_rules! check_inclusion {
    ($s1:expr, $s2:expr) => {{
        let s1 = $s1.as_bytes();
        let s2 = $s2.as_bytes();
        let (n1, n2) = (s1.len(), s2.len());
        if n1 > n2 {
            false
        } else {
            let mut c1 = [0u32; 26];
            let mut c2 = [0u32; 26];
            for i in 0..n1 {
                c1[(s1[i] - b'a') as usize] += 1;
                c2[(s2[i] - b'a') as usize] += 1;
            }
            if c1 == c2 {
                true
            } else {
                let mut found = false;
                for i in n1..n2 {
                    c2[(s2[i] - b'a') as usize] += 1;
                    c2[(s2[i - n1] - b'a') as usize] -= 1;
                    if c1 == c2 {
                        found = true;
                        break;
                    }
                }
                found
            }
        }
    }};
}

impl Solution {
    pub fn check_inclusion(s1: String, s2: String) -> bool {
        check_inclusion!(s1, s2)
    }
}