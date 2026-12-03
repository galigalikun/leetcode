fn main() {
    assert_eq!(Solution::longest_subsequence(vec![1, 2, 3, 4], 1), 4);
    assert_eq!(Solution::longest_subsequence(vec![1, 3, 5, 7], 1), 1);
    assert_eq!(
        Solution::longest_subsequence(vec![1, 5, 7, 8, 5, 3, 4, 2, 1], -2),
        4
    );
}

struct Solution;
impl Solution {
    pub fn longest_subsequence(arr: Vec<i32>, difference: i32) -> i32 {
        use std::collections::HashMap;
        let mut map = HashMap::new();
        let mut max = 0;
        for i in arr {
            let previous = i64::from(i) - i64::from(difference);
            let count = map.get(&previous).copied().unwrap_or(0) + 1;
            map.insert(i64::from(i), count);
            max = std::cmp::max(max, count);
        }
        max
    }
}
