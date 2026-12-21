fn main() {
    assert_eq!(
        Solution::paths_with_max_score(vec![
            "E23".to_string(),
            "2X2".to_string(),
            "12S".to_string()
        ]),
        vec![7, 1]
    );
    assert_eq!(
        Solution::paths_with_max_score(vec![
            "E12".to_string(),
            "1X1".to_string(),
            "21S".to_string()
        ]),
        vec![4, 2]
    );
    assert_eq!(
        Solution::paths_with_max_score(vec![
            "E11".to_string(),
            "XXX".to_string(),
            "11S".to_string()
        ]),
        vec![0, 0]
    );
}

struct Solution;
impl Solution {
    pub fn paths_with_max_score(board: Vec<String>) -> Vec<i32> {
        let n = board.len();
        if n == 0 || board[0].is_empty() {
            return vec![0, 0];
        }

        let m = board[0].len();
        let modulo = 1_000_000_007;
        let mut max_score = vec![vec![-1_i32; m]; n];
        let mut ways = vec![vec![0_i32; m]; n];

        for i in 0..n {
            for j in 0..m {
                let cell = board[i].as_bytes()[j];
                if cell == b'X' {
                    continue;
                }

                if i == 0 && j == 0 {
                    max_score[i][j] = 0;
                    ways[i][j] = 1;
                } else {
                    let predecessors = [
                        i.checked_sub(1).map(|r| (r, j)),
                        j.checked_sub(1).map(|c| (i, c)),
                        i.checked_sub(1)
                            .zip(j.checked_sub(1)),
                    ];

                    for predecessor in predecessors.into_iter().flatten() {
                        let (r, c) = predecessor;
                        if r >= n || c >= m || board[r].as_bytes()[c] == b'X' {
                            continue;
                        }

                        if max_score[r][c] == -1 {
                            continue;
                        }

                        let mut sum = max_score[r][c];
                        if matches!(cell, b'1'..=b'9') {
                            sum += (cell - b'0') as i32;
                        }

                        if sum > max_score[i][j] {
                            max_score[i][j] = sum;
                            ways[i][j] = ways[r][c];
                        } else if sum == max_score[i][j] {
                            ways[i][j] = (ways[i][j] + ways[r][c]) % modulo;
                        }
                    }
                }
            }
        }

        let (end_row, end_col) = (n - 1, m - 1);
        if max_score[end_row][end_col] == -1 {
            vec![0, 0]
        } else {
            vec![max_score[end_row][end_col], ways[end_row][end_col]]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn finds_max_score_and_single_path() {
        assert_eq!(
            Solution::paths_with_max_score(vec![
                "E23".to_string(),
                "2X2".to_string(),
                "12S".to_string()
            ]),
            vec![7, 1]
        );
    }

    #[test]
    fn counts_tied_paths() {
        assert_eq!(
            Solution::paths_with_max_score(vec![
                "E12".to_string(),
                "1X1".to_string(),
                "21S".to_string()
            ]),
            vec![4, 2]
        );
    }

    #[test]
    fn returns_zero_without_a_path() {
        assert_eq!(
            Solution::paths_with_max_score(vec![
                "E11".to_string(),
                "XXX".to_string(),
                "11S".to_string()
            ]),
            vec![0, 0]
        );
    }

    #[test]
    fn keeps_score_when_ways_modulo_is_zero() {
        assert_eq!(
            Solution::paths_with_max_score(vec![
                "EX11111111111111111111111111111111111111".to_string(),
                "1X11111111111111111111111111111111111111".to_string(),
                "1111111111111111111111111111111111111111".to_string(),
                "XX1XX1XX1XX1XX1XX1XX1XX1XX1XXX1111111111".to_string(),
                "XX11X11X11X11X11X11X11X11X11XX1111111111".to_string(),
                "XXX1XX1XX1XX1X11XX1XX1XX1XX1XX1111111111".to_string(),
                "XXX1XX1XX1XX1X11XX1XX1XX1XX1XX1111111111".to_string(),
                "XXX1XX1XX1XX1X11XX1XX1XX1XX1XX1111111111".to_string(),
                "XXX1XX1XX1XX1X11XX1XX1XX1XX1XX1111111111".to_string(),
                "XXX1XX1XX1XX1X11XX1XX1XX1XX1XX1111111111".to_string(),
                "XXX1XX1XX1XX1XX1XX1XX1XX1XX1XX1111111111".to_string(),
                "XXX1XX1XX1XX1XX1XX1XX1XX1XX1XXX111111111".to_string(),
                "XXX1XX1XX1XX1XX1XX1XX1XX1XX1XXX111111111".to_string(),
                "XXX1XX1XX1XX1XX1XX1XX1XX1XX1111111111111".to_string(),
                "XXX1XX1XX1XX1XX1XX1XX1XX1XX1XXX111111111".to_string(),
                "XXX1XX1XX1XX1XX1XX1XX1XX1XX1XXX111111111".to_string(),
                "XXX1XX1XX1XX1XX1XX1XX1XX1XX1XXX111111111".to_string(),
                "XXX1XX1XX1XX1XX1XX1XX1XX1XX1XXX111111111".to_string(),
                "XXX1XX1XX1XX1XX1XX1XX1XX1XX1111111111111".to_string(),
                "XXX1XX1XX1XX1XX1XX1XX1XX1XX1XXX111111111".to_string(),
                "XXX1XX1XX1XX1XX1XX1XX1XX1XX1XXX111111111".to_string(),
                "XXX1XX1XX1XX1XX1XX1XX1XX1XX1XXX111111111".to_string(),
                "XXX1XX1XX1XX1XX1XX1XX1XX1XX1XXX111111111".to_string(),
                "XXX1XX1XX1XX1XX1XX1XX1XX1XX1XXX111111111".to_string(),
                "XXX1XX1XX1XX1XX1XX1XX1XX1XX1XXX111111111".to_string(),
                "XXX1XX1XX1XX1XX1XX1XX1XX1XX1XXX111111111".to_string(),
                "XXX1XX1XX1XX1XX1XX1XX1XX1XX1111111111111".to_string(),
                "XXX1XX1XX1XX1XX1XX1XX1XX1XX1XXX111111111".to_string(),
                "XXX1XX1XX1XX1XX1XX1XX1XX1XX1XXX111111111".to_string(),
                "XXX1XX1XX1XX1XX1XX1XX1XX1XX1XXX111111111".to_string(),
                "XXX1XX1XX1XX1XX1XX1XX1XX1XX1111111111111".to_string(),
                "XXX1XX1XX1XX1XX1XX1XX1XX1XX1XXX111111111".to_string(),
                "XXX1XX1XX1XX1XX1XX1XX1XX1XX1111111111111".to_string(),
                "XXX1XX1XX1XX1XX1XX1XX1XX1XX1XX1111111111".to_string(),
                "XXX1XX1XX1XX1XX1XX1XX1XX1XX1XX1111111111".to_string(),
                "XXX1XX1XX1XX1XX1XX1XX1XX1XX1XXX111111111".to_string(),
                "XXX1XX1XX1XX1XX1XX1XX1XX1111111111111111".to_string(),
                "XXX1XX1XX1XX1XX1XX1XX1XX1XX1XXX111111111".to_string(),
                "XXX1XX1XX1XX1XX1XX1111111111111111111111".to_string(),
                "111111111111111111111111111111111111111S".to_string()
            ]),
            vec![77, 0]
        );
    }
}
