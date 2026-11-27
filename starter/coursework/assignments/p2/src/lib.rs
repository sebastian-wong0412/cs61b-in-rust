use std::fmt;

pub struct ArrayDeque<T> {
    slots: Vec<Option<T>>,
    head: usize,
    len: usize,
}

impl<T> ArrayDeque<T> {
    pub fn new() -> Self {
        Self {
            slots: (0..8).map(|_| None).collect(),
            head: 0,
            len: 0,
        }
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn capacity(&self) -> usize {
        self.slots.len()
    }
    pub fn push_front(&mut self, value: T) {
        todo!("front insertion")
    }
    pub fn push_back(&mut self, value: T) {
        todo!("back insertion")
    }
    pub fn pop_front(&mut self) -> Option<T> {
        todo!("front removal")
    }
    pub fn pop_back(&mut self) -> Option<T> {
        todo!("back removal")
    }
    pub fn front(&self) -> Option<&T> {
        self.get(0)
    }
    pub fn back(&self) -> Option<&T> {
        self.len.checked_sub(1).and_then(|i| self.get(i))
    }
    pub fn get(&self, index: usize) -> Option<&T> {
        todo!("logical index")
    }
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        (0..self.len).map(move |i| self.get(i).expect("occupied logical slot"))
    }
}

impl<T: PartialEq> PartialEq for ArrayDeque<T> {
    fn eq(&self, other: &Self) -> bool {
        todo!("logical equality")
    }
}

impl<T: fmt::Display> fmt::Display for ArrayDeque<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("format logical order")
    }
}
