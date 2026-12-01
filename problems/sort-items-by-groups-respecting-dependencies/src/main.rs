fn main() {
    let test1 = Solution::sort_items(
        8,
        2,
        vec![-1, -1, 1, 0, 0, 1, 0, -1],
        vec![
            vec![],
            vec![6],
            vec![5],
            vec![6],
            vec![3, 6],
            vec![],
            vec![],
            vec![]
        ]
    );
    println!("Test 1: {:?}", test1);
    verify_solution(test1, vec![-1, -1, 1, 0, 0, 1, 0, -1], vec![
        vec![],
        vec![6],
        vec![5],
        vec![6],
        vec![3, 6],
        vec![],
        vec![],
        vec![]
    ]);

    let test2 = Solution::sort_items(
        8,
        2,
        vec![-1, -1, 1, 0, 0, 1, 0, -1],
        vec![
            vec![],
            vec![6],
            vec![5],
            vec![6],
            vec![3],
            vec![],
            vec![4],
            vec![]
        ]
    );
    println!("Test 2: {:?}", test2);
    assert_eq!(test2, vec![]);
}

fn verify_solution(result: Vec<i32>, groups: Vec<i32>, before_items: Vec<Vec<i32>>) {
    if result.is_empty() {
        println!("  Empty result - cycle detected");
        return;
    }
    
    // Check all items are present
    let mut result_sorted = result.clone();
    result_sorted.sort();
    for i in 0..result.len() {
        assert_eq!(result_sorted[i], i as i32);
    }
    
    // Check dependencies
    for (i, deps) in before_items.iter().enumerate() {
        let pos_i = result.iter().position(|&x| x as usize == i).unwrap();
        for &dep in deps {
            let pos_dep = result.iter().position(|&x| x as usize == dep as usize).unwrap();
            assert!(pos_dep < pos_i, "Item {} depends on {}, but {} appears after {}", i, dep, dep, i);
        }
    }
    
    // Check group contiguity
    let mut item_pos = vec![0; result.len()];
    for (pos, &item) in result.iter().enumerate() {
        item_pos[item as usize] = pos;
    }
    for g in 0..groups.len() {
        let group_items: Vec<_> = groups.iter()
            .enumerate()
            .filter(|(_, &grp)| grp == groups[g as usize] || (grp == -1 && groups[g as usize] == -1))
            .map(|(idx, _)| idx)
            .collect();
        
        if group_items.is_empty() {
            continue;
        }
        
        let positions: Vec<_> = group_items.iter().map(|&i| item_pos[i]).collect();
        let min_pos = *positions.iter().min().unwrap();
        let max_pos = *positions.iter().max().unwrap();
        
        assert_eq!(max_pos - min_pos + 1, positions.len(), "Group items not contiguous");
    }
    
    println!("  ✓ Solution is valid");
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
