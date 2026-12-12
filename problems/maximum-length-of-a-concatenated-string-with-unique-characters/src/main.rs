fn main() {
    assert_eq!(Solution::max_length(vec!["un".to_string(),"iq".to_string(),"ue".to_string()]), 4);
    assert_eq!(Solution::max_length(vec!["cha".to_string(),"r".to_string(),"act".to_string(),"ers".to_string()]), 6);
    assert_eq!(Solution::max_length(vec!["abcdefghijklmnopqrstuvwxyz".to_string()]), 26);
    assert_eq!(Solution::max_length(vec!["aa".to_string(),"bb".to_string(),"cc".to_string()]), 0);
    assert_eq!(Solution::max_length(vec!["a".to_string(),"b".to_string(),"c".to_string(),"de".to_string()]), 5);
}

struct Solution;
impl Solution {
    pub fn max_length(arr: Vec<String>) -> i32 {
        let mut states = vec![(0_u32, 0_i32)];
        let mut max_length = 0;

        for word in arr {
            let mut word_mask = 0_u32;
            let mut valid = true;

            for c in word.bytes() {
                let bit = 1_u32 << (c - b'a');
                if word_mask & bit != 0 {
                    valid = false;
                    break;
                }
                word_mask |= bit;
            }

            if !valid {
                continue;
            }

            let snapshot = states.clone();
            for &(mask, length) in &snapshot {
                if mask & word_mask == 0 {
                    let combined_mask = mask | word_mask;
                    let combined_length = length + word.len() as i32;

                    if let Some((_, existing_length)) =
                        states.iter_mut().find(|(existing_mask, _)| *existing_mask == combined_mask)
                    {
                        *existing_length = (*existing_length).max(combined_length);
                    } else {
                        states.push((combined_mask, combined_length));
                    }

                    max_length = max_length.max(combined_length);
                }
            }
        }

        max_length
    }
}
