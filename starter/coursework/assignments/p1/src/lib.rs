struct Node<T> {
    value: T,
    prev: Option<usize>,
    next: Option<usize>,
}

pub struct LinkedDeque<T> {
    slots: Vec<Option<Node<T>>>,
    free: Vec<usize>,
    head: Option<usize>,
    tail: Option<usize>,
    len: usize,
}

impl<T> LinkedDeque<T> {
    pub fn new() -> Self {
        Self {
            slots: Vec::new(),
            free: Vec::new(),
            head: None,
            tail: None,
            len: 0,
        }
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    // These helpers manage slots. Your push and pop methods update the links.
    fn allocate(&mut self, node: Node<T>) -> usize {
        if let Some(index) = self.free.pop() {
            self.slots[index] = Some(node);
            index
        } else {
            self.slots.push(Some(node));
            self.slots.len() - 1
        }
    }

    fn release(&mut self, index: usize) -> Node<T> {
        let node = self.slots[index].take().expect("live slot");
        self.free.push(index);
        node
    }

    pub fn push_front(&mut self, value: T) {
        todo!("Make this value the new first item")
    }
    pub fn push_back(&mut self, value: T) {
        todo!("Make this value the new last item")
    }
    pub fn pop_front(&mut self) -> Option<T> {
        todo!("Remove and return the first item, or return None")
    }
    pub fn pop_back(&mut self) -> Option<T> {
        todo!("Remove and return the last item, or return None")
    }
    pub fn front(&self) -> Option<&T> {
        todo!("Borrow the first item or return None")
    }
    pub fn back(&self) -> Option<&T> {
        todo!("Borrow the last item or return None")
    }
    pub fn get(&self, index: usize) -> Option<&T> {
        todo!("Follow the links in a loop to find the item at index")
    }
    pub fn get_recursive(&self, index: usize) -> Option<&T> {
        todo!("Find the same item using recursion")
    }
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            deque: self,
            next: self.head,
        }
    }
}

pub struct Iter<'a, T> {
    deque: &'a LinkedDeque<T>,
    next: Option<usize>,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<Self::Item> {
        todo!("Return the current item and advance to the next node")
    }
}
