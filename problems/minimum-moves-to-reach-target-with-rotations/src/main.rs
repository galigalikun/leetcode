fn main() {
    println!("Run with 'cargo test' to test the solution");
}

struct Solution;
impl Solution {
    pub fn minimum_moves(grid: Vec<Vec<i32>>) -> i32 {
        let n = grid.len();
        
        // Starting position must be clear
        if grid[0][0] == 1 || grid[0][1] == 1 {
            return -1;
        }
        
        let mut queue = std::collections::VecDeque::new();
        let mut visited = std::collections::HashSet::new();
        
        let start_state = ((0, 0), (0, 1)); // horizontal position: (r, c) and (r, c+1)
        queue.push_back((start_state, 0)); // (state, moves)
        visited.insert(start_state);
        
        let target_state = ((n - 1, n - 2), (n - 1, n - 1)); // horizontal position
        
        while let Some((state, moves)) = queue.pop_front() {
            let ((r1, c1), (r2, c2)) = state;
            
            if state == target_state {
                return moves;
            }
            
            // Check if horizontal (same row, adjacent columns)
            if r1 == r2 && c1 + 1 == c2 {
                // Move right
                if c2 + 1 < n && grid[r1][c2 + 1] == 0 {
                    let next_state = ((r1, c1 + 1), (r1, c2 + 1));
                    if !visited.contains(&next_state) {
                        visited.insert(next_state);
                        queue.push_back((next_state, moves + 1));
                    }
                }
                
                // Move down
                if r1 + 1 < n && grid[r1 + 1][c1] == 0 && grid[r1 + 1][c2] == 0 {
                    let next_state = ((r1 + 1, c1), (r1 + 1, c2));
                    if !visited.contains(&next_state) {
                        visited.insert(next_state);
                        queue.push_back((next_state, moves + 1));
                    }
                }
                
                // Rotate clockwise (horizontal to vertical)
                // From (r, c) and (r, c+1) to (r, c) and (r+1, c)
                // Need both cells below to be empty
                if r1 + 1 < n && grid[r1 + 1][c1] == 0 && grid[r1 + 1][c2] == 0 {
                    let next_state = ((r1, c1), (r1 + 1, c1));
                    if !visited.contains(&next_state) {
                        visited.insert(next_state);
                        queue.push_back((next_state, moves + 1));
                    }
                }
            } else {
                // Vertical position (same column, adjacent rows)
                // Move down
                if r2 + 1 < n && grid[r2 + 1][c1] == 0 {
                    let next_state = ((r1 + 1, c1), (r2 + 1, c1));
                    if !visited.contains(&next_state) {
                        visited.insert(next_state);
                        queue.push_back((next_state, moves + 1));
                    }
                }
                
                // Move right
                if c1 + 1 < n && grid[r1][c1 + 1] == 0 && grid[r2][c1 + 1] == 0 {
                    let next_state = ((r1, c1 + 1), (r2, c1 + 1));
                    if !visited.contains(&next_state) {
                        visited.insert(next_state);
                        queue.push_back((next_state, moves + 1));
                    }
                }
                
                // Rotate counterclockwise (vertical to horizontal)
                // From (r, c) and (r+1, c) to (r, c) and (r, c+1)
                // Need both cells to the right to be empty
                if c1 + 1 < n && grid[r1][c1 + 1] == 0 && grid[r2][c1 + 1] == 0 {
                    let next_state = ((r1, c1), (r1, c1 + 1));
                    if !visited.contains(&next_state) {
                        visited.insert(next_state);
                        queue.push_back((next_state, moves + 1));
                    }
                }
            }
        }
        
        -1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example1() {
        assert_eq!(
            Solution::minimum_moves(vec![
                vec![0, 0, 0, 0, 0, 1],
                vec![1, 1, 0, 0, 1, 0],
                vec![0, 0, 0, 0, 1, 1],
                vec![0, 0, 1, 0, 1, 0],
                vec![0, 1, 1, 0, 0, 0],
                vec![0, 1, 1, 0, 0, 0]
            ]),
            11
        );
    }

    #[test]
    fn test_example2() {
        assert_eq!(
            Solution::minimum_moves(vec![
                vec![0, 0, 1, 1, 1, 1],
                vec![0, 0, 0, 0, 1, 1],
                vec![1, 1, 0, 0, 0, 1],
                vec![1, 1, 1, 0, 0, 1],
                vec![1, 1, 1, 0, 0, 1],
                vec![1, 1, 1, 0, 0, 0]
            ]),
            9
        );
    }

    #[test]
    fn test_large_grid_15x15() {
        assert_eq!(
            Solution::minimum_moves(vec![
                vec![0,0,1,0,0,0,0,0,0,0,0,0,0,0,0],
                vec![0,1,0,1,1,0,0,1,0,0,0,0,1,0,0],
                vec![0,1,0,0,0,0,1,0,0,1,0,0,0,0,0],
                vec![0,0,0,0,0,0,1,0,0,0,0,0,0,0,0],
                vec![0,0,0,0,0,0,1,1,0,0,0,0,0,0,0],
                vec![0,0,0,0,0,0,0,0,0,1,0,1,0,0,0],
                vec![0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],
                vec![0,0,0,1,0,1,0,0,1,0,0,0,1,0,0],
                vec![0,0,0,0,1,0,0,0,0,0,0,0,0,1,0],
                vec![0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],
                vec![0,0,0,1,0,0,0,0,0,0,0,0,0,0,0],
                vec![1,0,1,1,0,0,0,0,0,0,0,0,0,0,0],
                vec![0,0,0,0,0,0,0,0,0,0,0,0,0,1,0],
                vec![1,0,0,0,0,0,1,0,0,0,1,0,0,0,1],
                vec![0,0,1,0,1,0,0,0,0,0,0,0,0,0,0]
            ]),
            -1
        );
    }
}
