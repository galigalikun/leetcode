fn main() {
    assert_eq!(Solution::min_flips(vec![vec![0, 0], vec![0, 1]]), 3);
    assert_eq!(Solution::min_flips(vec![vec![0]]), 0);
    assert_eq!(Solution::min_flips(vec![vec![1, 0, 0], vec![1, 0, 0]]), -1);
}

struct Solution;
impl Solution {
    pub fn min_flips(mat: Vec<Vec<i32>>) -> i32 {
        let m = mat.len();
        if m == 0 {
            return 0;
        }
        let n = mat[0].len();
        if n == 0 {
            return 0;
        }

        let mut start = 0u16;
        for i in 0..m {
            for j in 0..n {
                let index = i * n + j;
                if mat[i][j] == 1 {
                    start |= 1u16 << index;
                }
            }
        }

        let mut flip_masks = vec![0u16; m * n];
        for i in 0..m {
            for j in 0..n {
                let mut mask = 0u16;
                let index = i * n + j;
                mask |= 1u16 << index;
                if i > 0 {
                    mask |= 1u16 << ((i - 1) * n + j);
                }
                if i + 1 < m {
                    mask |= 1u16 << ((i + 1) * n + j);
                }
                if j > 0 {
                    mask |= 1u16 << (i * n + j - 1);
                }
                if j + 1 < n {
                    mask |= 1u16 << (i * n + j + 1);
                }
                flip_masks[index] = mask;
            }
        }

        let mut queue = std::collections::VecDeque::new();
        let mut visited = vec![false; 1usize << (m * n)];
        queue.push_back((start, 0i32));
        visited[start as usize] = true;

        while !queue.is_empty() {
            let (current, steps) = queue.pop_front().unwrap();
            if current == 0 {
                return steps;
            }

            for &flip_mask in &flip_masks {
                let next = current ^ flip_mask;
                let next_index = next as usize;
                if !visited[next_index] {
                    visited[next_index] = true;
                    queue.push_back((next, steps + 1));
                }
            }
        }

        -1
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn returns_zero_when_already_zero() {
        assert_eq!(Solution::min_flips(vec![vec![0]]), 0);
        assert_eq!(Solution::min_flips(vec![vec![0, 0], vec![0, 0]]), 0);
    }

    #[test]
    fn returns_minimum_flip_count() {
        assert_eq!(Solution::min_flips(vec![vec![0, 0], vec![0, 1]]), 3);
        assert_eq!(Solution::min_flips(vec![vec![1, 1, 1], vec![1, 1, 1]]), 2);
    }

    #[test]
    fn returns_minus_one_when_not_reachable() {
        assert_eq!(Solution::min_flips(vec![vec![1, 0, 0], vec![1, 0, 0]]), -1);
    }
}
