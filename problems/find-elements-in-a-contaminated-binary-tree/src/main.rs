use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;
// Definition for a binary tree node.
#[derive(Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub val: i32,
    pub left: Option<Rc<RefCell<TreeNode>>>,
    pub right: Option<Rc<RefCell<TreeNode>>>,
}

impl TreeNode {
    #[inline]
    pub fn new(val: i32) -> Self {
        TreeNode {
            val,
            left: None,
            right: None,
        }
    }
}
struct FindElements {
    values: HashSet<i32>,
}

/**
 * `&self` means the method takes an immutable reference.
 * If you need a mutable reference, change it to `&mut self` instead.
 */
impl FindElements {
    fn new(root: Option<Rc<RefCell<TreeNode>>>) -> Self {
        let mut values = HashSet::new();
        let mut pending = Vec::new();

        if let Some(root) = root {
            pending.push((root, 0));
        }

        while let Some((node, value)) = pending.pop() {
            let mut node = node.borrow_mut();
            node.val = value;
            values.insert(value);

            if let Some(left) = &node.left {
                pending.push((left.clone(), 2 * value + 1));
            }
            if let Some(right) = &node.right {
                pending.push((right.clone(), 2 * value + 2));
            }
        }

        FindElements { values }
    }

    fn find(&self, target: i32) -> bool {
        self.values.contains(&target)
    }
}

/**
 * Your FindElements object will be instantiated and called as such:
 * let obj = FindElements::new(root);
 * let ret_1: bool = obj.find(target);
 */
fn main() {
    {
        let obj = FindElements::new(Some(Rc::new(RefCell::new(TreeNode {
            val: -1,
            left: None,
            right: Some(Rc::new(RefCell::new(TreeNode::new(-1)))),
        }))));
        assert_eq!(obj.find(1), false);
        assert_eq!(obj.find(2), true);
        assert_eq!(obj.find(0), true);
        assert_eq!(obj.find(-1), false);
    }
    {
        let obj = FindElements::new(Some(Rc::new(RefCell::new(TreeNode {
            val: -1,
            left: Some(Rc::new(RefCell::new(TreeNode {
                val: -1,
                left: Some(Rc::new(RefCell::new(TreeNode::new(-1)))),
                right: Some(Rc::new(RefCell::new(TreeNode::new(-1)))),
            }))),
            right: Some(Rc::new(RefCell::new(TreeNode::new(-1)))),
        }))));
        assert_eq!(obj.find(1), true);
        assert_eq!(obj.find(3), true);
        assert_eq!(obj.find(5), false);
        assert_eq!(obj.find(4), true);
    }
    {
        let obj = FindElements::new(Some(Rc::new(RefCell::new(TreeNode {
            val: -1,
            left: None,
            right: Some(Rc::new(RefCell::new(TreeNode {
                val: -1,
                left: Some(Rc::new(RefCell::new(TreeNode {
                    val: -1,
                    left: Some(Rc::new(RefCell::new(TreeNode::new(-1)))),
                    right: None,
                }))),
                right: None,
            }))),
        }))));
        assert_eq!(obj.find(2), true);
        assert_eq!(obj.find(3), false);
        assert_eq!(obj.find(4), false);
        assert_eq!(obj.find(5), true);
    }
}
