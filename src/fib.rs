//! Popuplation counts

use std::collections::VecDeque;

#[derive(Debug)]
struct Queue<T: Copy>(VecDeque<T>);

impl<T: Copy> Queue<T> {
    fn new(size: usize, initialize_to: T) -> Queue<T> {
        Queue(std::iter::repeat_n(initialize_to, size).collect())
    }

    fn from_vec(vec: &[T], initialize_to: T) -> Queue<T> {
        if vec.is_empty() {
            return Queue::new(0, initialize_to);
        }
        Queue(vec.iter().copied().collect())
    }

    // Push newest value at the front while preserving fixed size.
    fn push(&mut self, val: T) {
        self.0.push_front(val);
        self.0.pop_back();
    }

    fn get(&self, idx: usize) -> T {
        self.0[idx]
    }

    fn last(&self) -> Option<T> {
        self.0.back().copied()
    }
}

#[derive(Debug)]
pub struct Population {
    // Recent population counts used in the recurrence relation
    counts: Queue<usize>,
    // Number of children pairs per parent pair
    litter: usize,
    // Expected life of a pair
    life_expectancy: Option<usize>,
    index: usize,
}

// Implement `Iterator` for `Population`.
// The `Iterator` trait only requires a method to be defined for the `next` element.
impl Iterator for Population {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        let new_next: usize;

        if let Some(life_expectancy) = self.life_expectancy {
            if self.index < life_expectancy - 1 {
                new_next = self.counts.get(0) + self.counts.get(1) * self.litter;
            } else if self.index < life_expectancy {
                new_next = self.counts.get(0) + self.counts.get(1) * self.litter - 1;
            } else {
                new_next = self.counts.get(0) + self.counts.get(1) * self.litter
                    - self.counts.last().unwrap_or(0);
            }
        } else {
            new_next = self.counts.get(0) + self.counts.get(1) * self.litter;
        }
        self.counts.push(new_next);
        self.index += 1;
        Some(self.counts.get(1))
    }
}

/// Creates a population iterator
pub fn population(litter: usize) -> Population {
    Population {
        counts: Queue::from_vec(&[1usize, 0], 0usize),
        life_expectancy: None,
        litter,
        index: 0usize,
    }
}

/// Creates a population iterator for a population whose members have a
/// specified life expectancy
pub fn population_with_moratilty(litter: usize, life_expectancy: usize) -> Population {
    let mut counts = Queue::new(life_expectancy + 1, 0usize);
    counts.push(1usize);
    Population {
        counts,
        life_expectancy: Some(life_expectancy),
        litter,
        index: 0usize,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_can_create_a_queue() {
        let q = Queue::new(5usize, 0isize);
        assert_eq!(
            q.0.into_iter().collect::<Vec<_>>(),
            vec![0isize, 0, 0, 0, 0]
        );
    }

    #[test]
    fn it_can_add_to_a_queue() {
        let mut q = Queue::new(3usize, 0isize);
        q.push(7isize);
        assert_eq!(q.0.into_iter().collect::<Vec<_>>(), vec![7isize, 0, 0]);
    }
}
