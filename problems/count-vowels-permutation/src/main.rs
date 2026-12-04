fn main() {
    assert_eq!(Solution::count_vowel_permutation(1), 5);
    assert_eq!(Solution::count_vowel_permutation(2), 10);
    assert_eq!(Solution::count_vowel_permutation(3), 19);
    assert_eq!(Solution::count_vowel_permutation(5), 68);
    assert_eq!(Solution::count_vowel_permutation(144), 18208803);
}

struct Solution;
impl Solution {
    pub fn count_vowel_permutation(n: i32) -> i32 {
        const MOD: i64 = 1_000_000_007;

        if n <= 0 {
            return 0;
        }

        let mut dp = [1_i64; 5];

        for _ in 1..n {
            let [a, e, i, o, u] = dp;
            dp = [
                (e + i + u) % MOD,
                (a + i) % MOD,
                (e + o) % MOD,
                i,
                (i + o) % MOD,
            ];
        }

        dp.into_iter().fold(0_i64, |sum, count| (sum + count) % MOD) as i32
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn counts_known_results() {
        assert_eq!(Solution::count_vowel_permutation(1), 5);
        assert_eq!(Solution::count_vowel_permutation(2), 10);
        assert_eq!(Solution::count_vowel_permutation(3), 19);
        assert_eq!(Solution::count_vowel_permutation(5), 68);
        assert_eq!(Solution::count_vowel_permutation(144), 18_208_803);
    }

    #[test]
    fn handles_large_length() {
        assert_eq!(Solution::count_vowel_permutation(10_000), 76_428_576);
    }
}
