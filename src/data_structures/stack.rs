use super::linked_list::LinkedList;

pub struct Stack<T> {
    items: LinkedList<T>,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        Self {
            items: LinkedList::new(),
        }
    }

    pub fn push(&mut self, data: T) {
        self.items.push_front(data);
    }

    pub fn pop(&mut self) -> Option<T> {
        self.items.pop_front()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn contains(&self, value: &T) -> bool
        where
            T: PartialEq,
        {
            self.items.find_by(|item| item == value).is_some()
    }

    pub fn for_each<F>(&self, operation: F)
        where
            F: FnMut(&T),
        {
            self.items.for_each(operation);
    }
}

