struct CombinationIterator {
    chars: Vec<char>,
    indices: Vec<usize>,
    finished: bool,
}

/**
 * `&self` means the method takes an immutable reference.
 * If you need a mutable reference, change it to `&mut self` instead.
 */
impl CombinationIterator {
    fn new(characters: String, combination_length: i32) -> Self {
        let k = combination_length as usize;
        CombinationIterator {
            chars: characters.chars().collect(),
            indices: (0..k).collect(),
            finished: false,
        }
    }

    fn next(&mut self) -> String {
        let current = self
            .indices
            .iter()
            .map(|&idx| self.chars[idx])
            .collect::<String>();

        self.advance();
        current
    }

    fn has_next(&self) -> bool {
        !self.finished
    }

    fn advance(&mut self) {
        let n = self.chars.len();
        let k = self.indices.len();

        for i in (0..k).rev() {
            let max_index_at_i = n - k + i;
            if self.indices[i] < max_index_at_i {
                self.indices[i] += 1;
                for j in i + 1..k {
                    self.indices[j] = self.indices[j - 1] + 1;
                }
                return;
            }
        }

        self.finished = true;
    }
}

/**
 * Your CombinationIterator object will be instantiated and called as such:
 * let obj = CombinationIterator::new(characters, combinationLength);
 * let ret_1: String = obj.next();
 * let ret_2: bool = obj.has_next();
 */
fn main() {
    let mut obj = CombinationIterator::new("abc".to_string(), 2);
    assert_eq!(obj.next(), "ab");
    assert!(obj.has_next());
    assert_eq!(obj.next(), "ac");
    assert!(obj.has_next());
    assert_eq!(obj.next(), "bc");
    assert!(!obj.has_next());
}
