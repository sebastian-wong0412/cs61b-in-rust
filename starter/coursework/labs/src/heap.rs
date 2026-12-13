#[derive(Default)]
pub struct MinHeap {
    pub(crate) items: Vec<i32>,
}

impl MinHeap {
    pub fn as_slice(&self) -> &[i32] {
        &self.items
    }
    pub fn push(&mut self, _value: i32) {
        todo!("Add the item at the end, then check it against its parent")
    }
    pub fn pop_min(&mut self) -> Option<i32> {
        todo!("Remove the root and repair the heap")
    }
}
