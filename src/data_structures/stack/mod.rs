pub enum StackException {
    Overflow,
    Underflow,
}

pub struct Stack<const N: usize, T> {
    data: [Option<T>; N],
    top: usize,
}

impl<const N: usize, T> Default for Stack<N, T> {
    fn default() -> Self {
        Self {
            data: std::array::from_fn(|_| None),
            top: 0,
        }
    }
}

impl<const N: usize, T> Stack<N, T> {
    pub fn push(&mut self, t: T) -> Result<(), StackException> {
        if self.top == N {
            return Err(StackException::Overflow);
        }

        self.data[self.top] = Some(t);
        self.top += 1;
        Ok(())
    }

    pub fn pop(&mut self) -> Result<T, StackException> {
        if self.top == 0 {
            return Err(StackException::Underflow);
        }

        self.top -= 1;
        Ok(self.data[self.top].take().unwrap())
    }

    pub fn peek(&self) -> Result<&T, StackException> {
        if self.is_empty() {
            return Err(StackException::Underflow);
        }

        Ok(self.data[self.top - 1].as_ref().unwrap())
    }

    pub fn is_empty(&self) -> bool {
        self.top == 0
    }

    pub fn is_full(&self) -> bool {
        self.top == N
    }

    pub fn length(&self) -> usize {
        self.top
    }

    pub fn clear(&mut self) {
        while self.pop().is_ok() {}
    }
}
