fn main() {
    assert_eq!(Solution::max_freq("aababcaab".to_string(), 2, 3, 4), 2);
    assert_eq!(Solution::max_freq("aaaa".to_string(), 1, 3, 3), 2);
    assert_eq!(Solution::max_freq("a".to_string(), 1, 1, 1), 1);
    assert_eq!(Solution::max_freq("abcde".to_string(), 2, 2, 3), 1);
}

struct Solution;
impl Solution {
    pub fn max_freq(s: String, max_letters: i32, min_size: i32, max_size: i32) -> i32 {
        let min_size = min_size as usize;
        if min_size == 0 || max_size < min_size as i32 {
            return 0;
        }

        let chars = s.chars().collect::<Vec<_>>();
        if chars.len() < min_size {
            return 0;
        }

        let mut counts = std::collections::HashMap::new();
        let mut max_frequency = 0;

        for window in chars.windows(min_size) {
            let unique_letters = window
                .iter()
                .collect::<std::collections::HashSet<_>>()
                .len();
            if unique_letters <= max_letters as usize {
                let substring = window.iter().collect::<String>();
                let frequency = counts.entry(substring).or_insert(0);
                *frequency += 1;
                max_frequency = max_frequency.max(*frequency);
            }
        }

        max_frequency
    }
}
