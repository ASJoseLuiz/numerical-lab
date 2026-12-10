use crate::data_structures::linked_list::ops::LinkedListOps;

pub mod ops;

struct Node<T> {
    data: T,
    next: Option<Box<Node<T>>>,
}

pub struct LinkedList<T> {
    head: Option<Box<Node<T>>>,
    length: usize,
}

impl<T> Default for LinkedList<T> {
    fn default() -> Self {
        Self {
            head: None,
            length: 0,
        }
    }
}

impl<T> LinkedListOps<T> for LinkedList<T> {
    fn len(&self) -> usize {
        self.length
    }

    fn is_empty(&self) -> bool {
        self.length == 0
    }

    fn get(&self, index: usize) -> Option<&T> {
        let mut current = self.head.as_deref();

        for _ in 0..index {
            let node = current?;
            current = node.next.as_deref()
        }

        match current {
            Some(node) => Some(&node.data),
            None => None,
        }
    }

    fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        let mut current = self.head.as_deref_mut();

        for _ in 0..index {
            let node = current?;
            current = node.next.as_deref_mut();
        }

        match current {
            Some(node) => Some(&mut node.data),
            None => None,
        }
    }

    fn contains(&self, value: &T) -> bool
    where
        T: PartialEq,
    {
        let mut current = self.head.as_deref();

        while let Some(node) = current {
            if &node.data == value {
                return true;
            }

            current = node.next.as_deref();
        }

        false
    }

    fn push_front(&mut self, value: T) {
        let current = self.head.take();
        let new_node = Some(Box::new(Node {
            data: value,
            next: current,
        }));

        self.head = new_node;
        self.length += 1;
    }

    fn push_back(&mut self, value: T) {
        let mut current = &mut self.head;

        while let Some(node) = current {
            current = &mut node.next;
        }

        *current = Some(Box::new(Node {
            data: value,
            next: None,
        }));

        self.length += 1;
    }

    fn pop_front(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }

        let current = self.head.take()?;
        let Node { data, next } = *current;

        self.head = next;
        self.length -= 1;

        Some(data)
    }

    fn pop_back(&mut self) -> Option<T> {
        let mut current = &mut self.head;
        while current.as_ref()?.next.is_some() {
            current = &mut current.as_mut()?.next;
        }

        let taked_node = current.take()?;
        self.length -= 1;
        Some(taked_node.data)
    }

    fn insert(&mut self, index: usize, value: T) {
        let mut current = &mut self.head;

        for _ in 0..index {
            if let Some(node) = current {
                current = &mut node.next;
            }
        }

        let next = current.take();
        *current = Some(Box::new(Node { data: value, next }));
        self.length += 1;
    }

    fn remove(&mut self, index: usize) -> Option<T> {
        let mut current = &mut self.head;
        for _ in 0..index {
            if let Some(node) = current {
                current = &mut node.next;
            }
        }

        let removed = current.take()?;
        *current = removed.next;
        self.length -= 1;
        Some(removed.data)
    }

    fn clear(&mut self) {
        let mut current = self.head.take();
        while let Some(node) = current {
            current = node.next;
        }

        self.length = 0;
    }
}
