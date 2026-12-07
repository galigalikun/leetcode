fn main() {
    assert_eq!(Solution::die_simulator(2, vec![1, 1, 2, 2, 2, 3]), 34);
    assert_eq!(Solution::die_simulator(2, vec![1, 1, 1, 1, 1, 1]), 30);
    assert_eq!(Solution::die_simulator(3, vec![1, 1, 1, 2, 2, 3]), 181);
}

struct Solution;
impl Solution {
    pub fn die_simulator(n: i32, roll_max: Vec<i32>) -> i32 {
        const MOD: i64 = 1000000007;
        let n = n as usize;
        
        // dp[roll_count][die_number][consecutive_count]
        // die_number: 1-6 (index 1-6)
        // consecutive_count: 1 to roll_max[die_number-1]
        let mut dp = vec![vec![vec![0i64; 16]; 7]; n + 1];
        
        // Base case: first roll
        for die in 1..=6 {
            dp[1][die][1] = 1;
        }
        
        // Fill DP table
        for roll in 2..=n {
            for curr_die in 1..=6 {
                // Case 1: Roll a different die than the previous roll
                for prev_die in 1..=6 {
                    if prev_die != curr_die {
                        for prev_count in 1..=roll_max[prev_die - 1] as usize {
                            dp[roll][curr_die][1] = (dp[roll][curr_die][1] + dp[roll - 1][prev_die][prev_count]) % MOD;
                        }
                    }
                }
                
                // Case 2: Roll the same die as the previous roll
                let max_consecutive = roll_max[curr_die - 1] as usize;
                for consecutive in 2..=max_consecutive {
                    dp[roll][curr_die][consecutive] = (dp[roll][curr_die][consecutive] + dp[roll - 1][curr_die][consecutive - 1]) % MOD;
                }
            }
        }
        
        // Sum all valid final states
        let mut ans = 0i64;
        for die in 1..=6 {
            for consecutive in 1..=roll_max[die - 1] as usize {
                ans = (ans + dp[n][die][consecutive]) % MOD;
            }
        }
        
        ans as i32
    }
}
