pub enum QueueException {
    Full,
    Empty,
}

pub struct Queue<const N: usize, T> {
    data: [Option<T>; N],
    head: usize,
    tail: usize,
    length: usize,
}

impl<const N: usize, T> Default for Queue<N, T> {
    fn default() -> Self {
        Self {
            data: std::array::from_fn(|_| None),
            head: 0,
            tail: 0,
            length: 0,
        }
    }
}

impl<const N: usize, T> Queue<N, T> {
    pub fn enqueue(&mut self, t: T) -> Result<(), QueueException> {
        if self.is_full() {
            return Err(QueueException::Full);
        }

        self.data[self.tail] = Some(t);
        self.tail = (self.tail + 1) % N;
        self.length += 1;
        Ok(())
    }

    pub fn dequeue(&mut self) -> Result<T, QueueException> {
        if self.is_empty() {
            return Err(QueueException::Empty);
        }

        let dequeued = self.data[self.head].take().unwrap();
        self.head = (self.head + 1) % N;
        self.length -= 1;
        Ok(dequeued)
    }

    pub fn is_full(&self) -> bool {
        self.length == N
    }

    pub fn is_empty(&self) -> bool {
        self.length == 0
    }
}
