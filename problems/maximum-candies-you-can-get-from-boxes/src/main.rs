fn main() {
    assert_eq!(
        Solution::max_candies(
            vec![1, 0, 1, 0],
            vec![7, 5, 4, 100],
            vec![vec![], vec![], vec![1], vec![]],
            vec![vec![1, 2], vec![3], vec![], vec![]],
            vec![0]
        ),
        16
    );
    assert_eq!(
        Solution::max_candies(
            vec![1, 0, 0, 0, 0, 0],
            vec![1, 1, 1, 1, 1, 1],
            vec![vec![], vec![1, 2, 3, 4, 5], vec![], vec![], vec![], vec![]],
            vec![vec![1, 2, 3, 4, 5], vec![], vec![], vec![], vec![], vec![]],
            vec![0]
        ),
        1
    );
}

struct Solution;
impl Solution {
    pub fn max_candies(
        status: Vec<i32>,
        candies: Vec<i32>,
        keys: Vec<Vec<i32>>,
        contained_boxes: Vec<Vec<i32>>,
        initial_boxes: Vec<i32>,
    ) -> i32 {
        let n = status.len();
        let mut found = vec![false; n];
        let mut opened = vec![false; n];
        let mut has_key = vec![false; n];
        let mut queue = std::collections::VecDeque::new();

        for &box_id in &initial_boxes {
            let box_id = box_id as usize;
            found[box_id] = true;
            if status[box_id] == 1 {
                queue.push_back(box_id);
            }
        }

        let mut result = 0;
        while let Some(box_id) = queue.pop_front() {
            if opened[box_id] {
                continue;
            }

            opened[box_id] = true;
            result += candies[box_id];

            for &contained in &contained_boxes[box_id] {
                let contained = contained as usize;
                found[contained] = true;
                if status[contained] == 1 || has_key[contained] {
                    queue.push_back(contained);
                }
            }

            for &key in &keys[box_id] {
                let key = key as usize;
                has_key[key] = true;
                if found[key] && !opened[key] {
                    queue.push_back(key);
                }
            }
        }

        result
    }
}
