fn main() {
    assert_eq!(Solution::circular_permutation(2, 3), vec![3, 2, 0, 1]);
}

struct Solution;
impl Solution {
    pub fn circular_permutation(n: i32, start: i32) -> Vec<i32> {
        let size = 1i32 << n;
        let mut gray_code = (0..size).map(|i| i ^ (i >> 1)).collect::<Vec<_>>();

        let start_index = gray_code.iter().position(|&value| value == start).unwrap();
        gray_code.rotate_left(start_index);
        gray_code
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(Solution::circular_permutation(2, 3), vec![3, 2, 0, 1]);
        assert_eq!(
            Solution::circular_permutation(3, 2),
            vec![2, 6, 7, 5, 4, 0, 1, 3]
        );
    }

    #[test]
    fn permutation_and_circular_adjacency() {
        for n in 1..=5 {
            for start in 0..(1 << n) {
                let result = Solution::circular_permutation(n, start);
                let mut sorted = result.clone();
                sorted.sort_unstable();

                assert_eq!(sorted, (0..(1 << n)).collect::<Vec<_>>());
                assert_eq!(result[0], start);
                for pair in result.windows(2) {
                    assert_eq!((pair[0] ^ pair[1]).count_ones(), 1);
                }
                assert_eq!(
                    (result[result.len() - 1] ^ result[0]).count_ones(),
                    1
                );
            }
        }
    }
}
