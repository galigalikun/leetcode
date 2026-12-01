fn main() {}

struct Solution;
impl Solution {
    pub fn remove_duplicates(s: String, k: i32) -> String {
        let mut stack: Vec<(char, i32)> = Vec::new();
        for c in s.chars() {
            if let Some((last, count)) = stack.last_mut() {
                if *last == c {
                    *count += 1;
                    if *count == k {
                        stack.pop();
                    }
                } else {
                    stack.push((c, 1));
                    if k == 1 {
                        stack.pop();
                    }
                }
            } else {
                stack.push((c, 1));
                if k == 1 {
                    stack.pop();
                }
            }
        }
        let mut s = String::new();
        for (c, count) in stack {
            for _ in 0..count {
                s.push(c);
            }
        }
        return s;
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn removes_adjacent_duplicates() {
        assert_eq!(Solution::remove_duplicates("abcd".to_string(), 2), "abcd");
        assert_eq!(
            Solution::remove_duplicates("deeedbbcccbdaa".to_string(), 3),
            "aa"
        );
        assert_eq!(
            Solution::remove_duplicates("pbbcggttciiippooaais".to_string(), 2),
            "ps"
        );
        assert_eq!(Solution::remove_duplicates("abbaca".to_string(), 2), "ca");
        assert_eq!(Solution::remove_duplicates("aaab".to_string(), 3), "b");
        assert_eq!(Solution::remove_duplicates("baab".to_string(), 2), "");
        assert_eq!(Solution::remove_duplicates("ab".to_string(), 1), "");
    }
}
