pub struct CircularBuffer<T> {
    buffer: Vec<T>,
    size: usize,
    idx: usize,
}

impl<T> CircularBuffer<T> {
    pub fn new(size: usize) -> Self {
        Self {
            buffer: Vec::with_capacity(size),
            size,
            idx: 0,
        }
    }

    pub fn push(&mut self, elem: T) {
        if self.size == 0 {
            return;
        }

        if self.buffer.len() < self.size {
            self.buffer.push(elem);
        } else {
            self.buffer[self.idx] = elem;
        }
        self.idx = (self.idx + 1) % self.size;
    }
}

impl<T: PartialEq> CircularBuffer<T> {
    pub fn contains(&self, elem: &T) -> bool {
        self.buffer.contains(elem)
    }
}

#[cfg(test)]
mod tests {
    use super::CircularBuffer;

    #[test]
    fn retains_only_the_most_recent_values() {
        let mut buffer = CircularBuffer::new(2);
        for value in 1..=4 {
            buffer.push(value);
        }

        assert!(!buffer.contains(&1));
        assert!(!buffer.contains(&2));
        assert!(buffer.contains(&3));
        assert!(buffer.contains(&4));
    }

    #[test]
    fn zero_capacity_disables_deduplication() {
        let mut buffer = CircularBuffer::new(0);
        buffer.push(1);
        assert!(!buffer.contains(&1));
    }
}
