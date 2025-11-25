use std::hint::assert_unchecked;

/// Yields every permutation of elements using [Heap's Algorithm](https://en.wikipedia.org/wiki/Heap's_algorithm).
/// Note that this implementation assumes all elements of the sequence are unique. In other words, duplicate elements
/// will yield duplicate permutations.
///
/// There will be _n_! permutations for a sequence of length _n_.
pub struct Permutations<T> {
    elements: Vec<T>,
    stack_index: usize,
    stack_state: Vec<usize>,
}

impl<T> Permutations<T> {
    /// Create a new `Permutations` using owned data. Note that this will perform swaps on the `T` elements, so if `T`
    /// is a very large type you should consider using the following instead:
    ///
    /// ```rust
    /// # use permute::Permutations;
    /// let elements: Vec<u128> = (0..=5).collect();
    /// let permutations: Permutations<&u128> = elements.iter().into();
    /// ```
    pub fn new(elements: Vec<T>) -> Self {
        let len = elements.len();
        Self {
            elements,
            stack_index: 0,
            stack_state: vec![0; len],
        }
    }

    /// Returns the next permutation, or `None` if all permutations have already been iterated over
    pub fn next_permutation(&mut self) -> Option<&[T]> {
        // UNSAFE: the `new` fn is the only way this struct is created, and it guarantees these two Vecs have equal size
        unsafe { assert_unchecked(self.elements.len() == self.stack_state.len()) }
        if self.stack_index == 0 {
            // output initial permutation of `elements`
            self.stack_index += 1;
            Some(self.elements.as_slice())
        } else {
            while self.stack_index < self.elements.len() {
                if self.stack_state[self.stack_index] < self.stack_index {
                    if self.stack_index.is_multiple_of(2) {
                        // even stack frame
                        self.elements.swap(0, self.stack_index);
                    } else {
                        // odd stack frame
                        let idx = self.stack_state[self.stack_index];
                        unsafe { assert_unchecked(idx < self.elements.len()) }
                        self.elements.swap(idx, self.stack_index);
                    }
                    self.stack_state[self.stack_index] += 1; // increment counter
                    self.stack_index = 1; // reset stack index
                    return Some(self.elements.as_slice());
                } else {
                    self.stack_state[self.stack_index] = 0; // reset counter
                    self.stack_index += 1; // increment stack index
                }
            }
            None
        }
    }
}

impl<I, T> From<I> for Permutations<T>
where
    I: IntoIterator<Item = T>,
{
    /// Collects the elements from this IntoIterator into a new Permutations object
    fn from(into_iter: I) -> Self {
        let elements: Vec<T> = into_iter.into_iter().collect();
        Permutations::new(elements)
    }
}
