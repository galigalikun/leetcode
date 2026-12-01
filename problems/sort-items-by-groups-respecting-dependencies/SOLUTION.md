# Sort Items by Groups Respecting Dependencies

## Problem Summary
Given `n` items, `m` groups, and dependency constraints, sort items such that:
1. Items in the same group are contiguous
2. All dependency constraints are satisfied (before_items[i] must come before item i)
3. Return empty list if no valid solution exists (cycle detected)

## Algorithm

### Approach: Two-Level Topological Sort
The solution uses a two-level topological sort:
1. **Group Level**: Build a dependency graph between groups (group A must come before group B if any item in B depends on any item in A)
2. **Item Level**: Within each group, build a dependency graph between items

### Steps:

1. **Assign Group IDs**: Items with group -1 get unique new group IDs (each becomes its own group)

2. **Build Dependency Graphs**:
   - Item graph: directed edge from item A to item B if A must come before B
   - Group graph: directed edge from group A to group B if any item in B depends on any item in A
   - Use HashSet for group edges to avoid duplicates

3. **Topological Sort - Groups**:
   - Use Kahn's algorithm with a priority queue (min-heap)
   - Process groups with indegree 0 (no dependencies)
   - When a group is processed, decrement indegrees of dependent groups

4. **Topological Sort - Items**:
   - For each group being processed, perform item-level topological sort
   - Only process items within the current group whose dependencies are satisfied
   - Use priority queue (min-heap) to process items in ascending ID order for deterministic results

5. **Cycle Detection**: If final result size < n, a cycle exists, return empty vector

### Complexity:
- Time: O((n + m) + (V + E)) where V = number of groups, E = number of group edges
- Space: O(n + m) for graphs and queues

## Implementation Details
- Use `std::collections::HashSet` for group edges to prevent duplicate edges and ensure each group pair has at most one edge
- Use `std::cmp::Reverse` with `BinaryHeap` to create min-heaps
- Track `item_indegree` for all items (across all groups) for correct dependency checking
- Track `group_indegree` to know when groups can be processed

## Verification
Both test cases pass and satisfy all constraints:
- All dependencies respected
- Items in same group are contiguous
- Cycle detection working correctly
