use std::cell::RefCell;
use std::rc::Rc;

struct Node<T> {
    data: Option<T>,
    next: Option<Rc<RefCell<Node<T>>>>,
}

pub struct Queue<T> {
    head: Option<Rc<RefCell<Node<T>>>>,
    tail: Option<Rc<RefCell<Node<T>>>>,
    len: usize,
}

impl<T> Queue<T> {
    pub fn new() -> Self {
        Self {
            head: None,
            tail: None,
            len: 0,
        }
    }

    pub fn enqueue(&mut self, data: T) {
        let new_node = Rc::new(RefCell::new(Node {
            data: Some(data),
            next: None,
        }));

        match self.tail.take() {
            Some(tail) => {
                tail.borrow_mut().next = Some(Rc::clone(&new_node));
                self.tail = Some(new_node);
            }
            None => {
                self.head = Some(Rc::clone(&new_node));
                self.tail = Some(new_node);
            }
        }

        self.len += 1;
    }

    pub fn dequeue(&mut self) -> Option<T> {
        self.head.take().map(|head| {
            let mut node = head.borrow_mut();
            self.head = node.next.take();

            if self.head.is_none() {
                self.tail = None;
            }

            self.len -= 1;
            node.data.take().unwrap()
        })
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn len(&self) -> usize {
        self.len
    }
}
