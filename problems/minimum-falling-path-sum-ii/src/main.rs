fn main() {
    assert_eq!(
        Solution::min_falling_path_sum(vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]),
        13
    );
    assert_eq!(Solution::min_falling_path_sum(vec![vec![7]]), 7);
}

struct Solution;
impl Solution {
    pub fn min_falling_path_sum(grid: Vec<Vec<i32>>) -> i32 {
        let mut dp = grid[0].clone();

        for row in 1..grid.len() {
            let mut first = (i32::MAX, 0);
            let mut second = (i32::MAX, 0);

            for (column, &value) in dp.iter().enumerate() {
                if value < first.0 {
                    second = first;
                    first = (value, column);
                } else if value < second.0 {
                    second = (value, column);
                }
            }

            let mut next = vec![0; grid[row].len()];
            for (column, &value) in grid[row].iter().enumerate() {
                let previous = if column == first.1 {
                    second.0
                } else {
                    first.0
                };
                next[column] = value + previous;
            }
            dp = next;
        }

        dp.into_iter().min().unwrap()
    }
}
