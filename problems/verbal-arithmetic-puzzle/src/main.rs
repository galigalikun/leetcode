fn main() {
    assert_eq!(Solution::is_solvable(vec!["SEND".to_string(),"MORE".to_string()], "MONEY".to_string()), true);
    assert_eq!(Solution::is_solvable(vec!["SIX".to_string(),"SEVEN".to_string(),"SEVEN".to_string()], "TWENTY".to_string()), true);
    assert_eq!(Solution::is_solvable(vec!["LEET".to_string(),"CODE".to_string()], "POINT".to_string()), false);
    assert_eq!(Solution::is_solvable(vec!["A".to_string(),"A".to_string()], "B".to_string()), true);
    assert_eq!(Solution::is_solvable(vec!["A".to_string(),"B".to_string()], "C".to_string()), true);
    assert_eq!(Solution::is_solvable(vec!["A".to_string()], "A".to_string()), true);
    assert_eq!(Solution::is_solvable(vec!["A".to_string(),"B".to_string()], "A".to_string()), true);
}

struct Solution;
impl Solution {
    pub fn is_solvable(words: Vec<String>, result: String) -> bool {
        let mut seen = [false; 26];
        let mut leading = [false; 26];
        let mut char_count = 0;
        let mut max_len = result.len();

        for word in words.iter() {
            max_len = max_len.max(word.len());
            if word.len() > 1 {
                if let Some(first) = word.as_bytes().first() {
                leading[(first - b'A') as usize] = true;
                }
            }
            for &byte in word.as_bytes() {
                let idx = (byte - b'A') as usize;
                if !seen[idx] {
                    seen[idx] = true;
                    char_count += 1;
                }
            }
        }
        if result.len() > 1 {
            if let Some(first) = result.as_bytes().first() {
                leading[(first - b'A') as usize] = true;
            }
        }
        for &byte in result.as_bytes() {
            let idx = (byte - b'A') as usize;
            if !seen[idx] {
                seen[idx] = true;
                char_count += 1;
            }
        }

        if char_count > 10 {
            return false;
        }

        let mut digits = [-1i8; 26];
        let mut used = [false; 10];

        fn solve(
            column: usize,
            carry: i32,
            max_len: usize,
            words: &Vec<String>,
            result: &String,
            leading: &[bool; 26],
            digits: &mut [i8; 26],
            used: &mut [bool; 10],
        ) -> bool {
            if column >= max_len {
                return carry == 0;
            }

            let mut column_chars = [false; 26];
            for word in words.iter() {
                if column < word.len() {
                    let idx = (word.as_bytes()[word.len() - 1 - column] - b'A') as usize;
                    column_chars[idx] = true;
                }
            }
            if column < result.len() {
                let idx = (result.as_bytes()[result.len() - 1 - column] - b'A') as usize;
                column_chars[idx] = true;
            }

            let mut unassigned = Vec::new();
            for idx in 0..26 {
                if column_chars[idx] && digits[idx] == -1 {
                    unassigned.push(idx);
                }
            }

            fn assign(
                position: usize,
                unassigned: &[usize],
                column: usize,
                carry: i32,
                max_len: usize,
                words: &Vec<String>,
                result: &String,
                leading: &[bool; 26],
                digits: &mut [i8; 26],
                used: &mut [bool; 10],
            ) -> bool {
                if position < unassigned.len() {
                    let idx = unassigned[position];
                    for digit in 0..10 {
                        if used[digit] {
                            continue;
                        }
                        if leading[idx] && digit == 0 {
                            continue;
                        }
                        used[digit] = true;
                        digits[idx] = digit as i8;
                        if assign(
                            position + 1,
                            unassigned,
                            column,
                            carry,
                            max_len,
                            words,
                            result,
                            leading,
                            digits,
                            used,
                        ) {
                            return true;
                        }
                        digits[idx] = -1;
                        used[digit] = false;
                    }
                    return false;
                }

                let mut sum = carry;
                for word in words.iter() {
                    if column < word.len() {
                        let idx = (word.as_bytes()[word.len() - 1 - column] - b'A') as usize;
                        sum += digits[idx] as i32;
                    }
                }

                if column < result.len() {
                    let idx = (result.as_bytes()[result.len() - 1 - column] - b'A') as usize;
                    if sum % 10 != digits[idx] as i32 {
                        return false;
                    }
                } else if sum % 10 != 0 {
                    return false;
                }

                solve(
                    column + 1,
                    sum / 10,
                    max_len,
                    words,
                    result,
                    leading,
                    digits,
                    used,
                )
            }

            assign(
                0,
                &unassigned,
                column,
                carry,
                max_len,
                words,
                result,
                leading,
                digits,
                used,
            )
        }

        solve(
            0,
            0,
            max_len,
            &words,
            &result,
            &leading,
            &mut digits,
            &mut used,
        )
    }
}
