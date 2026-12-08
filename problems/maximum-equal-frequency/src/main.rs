fn main() {
    assert_eq!(Solution::max_equal_freq(vec![2, 2, 1, 1, 5, 3, 3, 5]), 7);
    assert_eq!(
        Solution::max_equal_freq(vec![1, 1, 1, 2, 2, 2, 3, 3, 3, 4, 4, 4, 5]),
        13
    );
    assert_eq!(Solution::max_equal_freq(vec![1]), 1);
    assert_eq!(Solution::max_equal_freq(vec![1, 2, 3, 4]), 4);
    assert_eq!(Solution::max_equal_freq(vec![1, 1, 2]), 3);
}

struct Solution;
impl Solution {
    pub fn max_equal_freq(nums: Vec<i32>) -> i32 {
        let mut counts = vec![0usize; 100001];
        let mut frequencies = vec![0usize; 100001];
        let mut max_frequency = 0usize;
        let mut result = 0;

        for (index, &num) in nums.iter().enumerate() {
            let value = num as usize;
            let old_frequency = counts[value];
            counts[value] += 1;
            let new_frequency = counts[value];

            if old_frequency > 0 {
                frequencies[old_frequency] -= 1;
            }
            frequencies[new_frequency] += 1;
            max_frequency = max_frequency.max(new_frequency);

            let prefix_length = index + 1;

            // Every value occurred once, or removing a singleton leaves equal counts.
            let only_singletons_or_one_singleton =
                max_frequency == 1
                    || (frequencies[1] == 1
                        && frequencies[max_frequency] * max_frequency == prefix_length - 1);

            // One value has one more occurrence than all the remaining values.
            let one_extra_occurrence = frequencies[max_frequency] == 1
                && max_frequency > 1
                && frequencies[max_frequency - 1] * (max_frequency - 1)
                    == prefix_length - max_frequency;

            if only_singletons_or_one_singleton || one_extra_occurrence {
                result = prefix_length as i32;
            }
        }

        result
    }
}
