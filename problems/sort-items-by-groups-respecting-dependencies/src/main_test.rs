fn main() {
    println!("Test case 2:");
    let result = Solution::sort_items(
        8,
        2,
        vec![-1, -1, 1, 0, 0, 1, 0, -1],
        vec![
            vec![],
            vec![6],
            vec![5],
            vec![6],
            vec![3],      // Changed from [3, 6] to [3]
            vec![],
            vec![4],      // Changed: 4 depends on 6
            vec![]
        ]
    );
    println!("Result: {:?}", result);
    println!("Expected: []");
}

struct Solution;
impl Solution {
    pub fn sort_items(n: i32, m: i32, group: Vec<i32>, before_items: Vec<Vec<i32>>) -> Vec<i32> {
        let mut group_id = m;
        let mut group = group;
        
        // Assign new group IDs to items with group -1
        for i in 0..n as usize {
            if group[i] == -1 {
                group[i] = group_id;
                group_id += 1;
            }
        }
        
        let mut group_items = vec![vec![]; group_id as usize];
        let mut group_indegree = vec![0; group_id as usize];
        let mut item_indegree = vec![0; n as usize];
        let mut item_graph = vec![vec![]; n as usize];
        let mut group_graph = vec![std::collections::HashSet::new(); group_id as usize];

        for i in 0..n as usize {
            group_items[group[i] as usize].push(i);
        }

        // Build dependency graphs
        for i in 0..n as usize {
            let cur_group = group[i] as usize;
            for &before_item in &before_items[i] {
                let before_item = before_item as usize;
                let before_group = group[before_item] as usize;

                item_graph[before_item].push(i);
                item_indegree[i] += 1;

                // Add group dependency edge only once per pair
                if before_group != cur_group && group_graph[before_group].insert(cur_group) {
                    group_indegree[cur_group] += 1;
                }
            }
        }

        // Process groups in topological order using a priority queue (min-heap by group ID)
        let mut group_queue = std::collections::BinaryHeap::new();
        for i in 0..group_id as usize {
            if group_indegree[i] == 0 {
                group_queue.push(std::cmp::Reverse(i));
            }
        }

        let mut res = vec![];
        while !group_queue.is_empty() {
            let cur_group = group_queue.pop().unwrap().0;
            
            // Process all items in this group using a priority queue (sort by item ID)
            let mut item_pq = std::collections::BinaryHeap::new();
            for &item in &group_items[cur_group] {
                if item_indegree[item] == 0 {
                    item_pq.push(std::cmp::Reverse(item));
                }
            }

            while !item_pq.is_empty() {
                let cur_item = item_pq.pop().unwrap().0;
                res.push(cur_item as i32);
                
                // Decrement indegrees of dependent items
                for &next_item in &item_graph[cur_item] {
                    item_indegree[next_item] -= 1;
                    
                    let next_group = group[next_item] as usize;
                    if next_group == cur_group && item_indegree[next_item] == 0 {
                        // Add to current group's item queue
                        item_pq.push(std::cmp::Reverse(next_item));
                    }
                }
            }

            // After processing a group, add dependent groups to the priority queue
            for &next_group in &group_graph[cur_group] {
                group_indegree[next_group] -= 1;
                if group_indegree[next_group] == 0 {
                    group_queue.push(std::cmp::Reverse(next_group));
                }
            }
        }

        if res.len() == n as usize {
            res
        } else {
            vec![]
        }
    }
}
