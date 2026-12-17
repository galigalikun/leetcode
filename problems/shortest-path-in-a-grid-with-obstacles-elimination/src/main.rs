fn main() {
    assert_eq!(
        Solution::shortest_path(
            vec![
                vec![0, 0, 0],
                vec![1, 1, 0],
                vec![0, 0, 0],
                vec![0, 1, 1],
                vec![0, 0, 0]
            ],
            1
        ),
        6
    );
    assert_eq!(
        Solution::shortest_path(vec![vec![0, 1, 1], vec![1, 1, 1], vec![1, 0, 0]], 1),
        -1
    );
}

struct Solution;
impl Solution {
    pub fn shortest_path(grid: Vec<Vec<i32>>, k: i32) -> i32 {
        if grid.is_empty() || grid[0].is_empty() {
            return -1;
        }

        let m = grid.len();
        let n = grid[0].len();
        let k = k.max(0) as usize;
        let mut visited = vec![vec![vec![false; k + 1]; n]; m];
        let mut queue = std::collections::VecDeque::new();
        queue.push_back((0usize, 0usize, 0usize, 0i32));
        visited[0][0][0] = true;

        while let Some((row, col, eliminated, steps)) = queue.pop_front() {
            if row == m - 1 && col == n - 1 {
                return steps;
            }

            for (dr, dc) in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)] {
                let next_row = row as isize + dr;
                let next_col = col as isize + dc;
                if next_row < 0 || next_row >= m as isize || next_col < 0 || next_col >= n as isize
                {
                    continue;
                }

                let next_row = next_row as usize;
                let next_col = next_col as usize;
                let next_eliminated = eliminated + (grid[next_row][next_col] == 1) as usize;
                if next_eliminated > k || visited[next_row][next_col][next_eliminated] {
                    continue;
                }

                visited[next_row][next_col][next_eliminated] = true;
                queue.push_back((next_row, next_col, next_eliminated, steps + 1));
            }
        }

        -1
    }
}
