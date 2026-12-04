#[derive(Debug)]
struct Node<T> {
    data: T,
    next: Option<Box<Node<T>>>,
}

#[derive(Debug)]
pub struct LinkedList<T> {
    head: Option<Box<Node<T>>>,
    len: usize,
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        Self {
            head: None,
            len: 0,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn push_front(&mut self, data: T) {
        let new_node = Box::new(Node {
            data,
            next: self.head.take(),
        });

        self.head = Some(new_node);
        self.len += 1;
    }

    pub fn pop_front(&mut self) -> Option<T> {
        self.head.take().map(|mut node| {
            self.head = node.next.take();
            self.len -= 1;
            node.data
        })
    }

    pub fn push_back(&mut self, data: T) {
        let mut current = &mut self.head;

        while let Some(node) = current {
            current = &mut node.next;
        }

        *current = Some(Box::new(Node {
            data,
            next: None,
        }));

        self.len += 1;
    }

    pub fn for_each<F>(&self, mut operation: F)
    where
        F: FnMut(&T),
    {
        let mut current = self.head.as_deref();

        while let Some(node) = current {
            operation(&node.data);
            current = node.next.as_deref();
        }
    }

    pub fn find_by<F>(&self, mut predicate: F) -> Option<&T>
where
    F: FnMut(&T) -> bool,
{
    let mut current = self.head.as_deref();

    while let Some(node) = current {
        if predicate(&node.data) {
            return Some(&node.data);
        }

        current = node.next.as_deref();
    }

    None
}

pub fn remove_by<F>(&mut self, mut predicate: F) -> Option<T>
where
    F: FnMut(&T) -> bool,
{
    let mut current = &mut self.head;

    loop {
        let should_remove = match current.as_ref() {
            Some(node) => predicate(&node.data),
            None => return None,
        };

        if should_remove {
            let mut removed = current.take().unwrap();
            *current = removed.next.take();
            self.len -= 1;

            return Some(removed.data);
        }

        current = &mut current.as_mut().unwrap().next;
    }
}
}




