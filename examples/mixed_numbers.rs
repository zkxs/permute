use permute::Permutations;
use std::time::Instant;

/// This example solves the terrible math problem from https://www.youtube.com/watch?v=7X3jG5X4VIs
fn main() {
    let start = Instant::now();
    let digits: Vec<u8> = (1..=9).collect();
    let mut digit_permutations = Permutations::new(digits);
    let mut solutions = Vec::new();
    while let Some(permutation) = digit_permutations.next_permutation() {
        if solution::is_valid(permutation) {
            solutions.push(permutation.to_vec());
        }
    }
    let elapsed = start.elapsed();
    println!("{} solutions found in {}μs", solutions.len(), elapsed.as_micros());
    for solution in solutions {
        println!(
            "{}+{}/{} + {}+{}/{} == {}+{}/{}",
            solution[0],
            solution[1],
            solution[2],
            solution[3],
            solution[4],
            solution[5],
            solution[6],
            solution[7],
            solution[8],
        );
    }
}

mod solution {
    use std::hint::assert_unchecked;

    /// Check if a solution is valid for the equation
    /// a+b/c + d+e/f == g+h/i
    ///
    /// This is equivalent to `A[0]+A[1]/A[2] + A[3]+A[4]/A[5] == A[6]+A[7]/A[8]`
    pub fn is_valid(solution: &[u8]) -> bool {
        unsafe { assert_unchecked(solution.len() == 9) }
        is_proper(solution) && is_equal(solution)
    }

    /// Check if all fractions are proper. In `A[0]+A[1]/A[2] + A[3]+A[4]/A[5] == A[6]+A[7]/A[8]`
    /// we must check `A[1]/A[2]`, `A[4]/A[5]`, and `A[7]/A[8]`
    #[inline(always)]
    fn is_proper(solution: &[u8]) -> bool {
        unsafe { assert_unchecked(solution.len() == 9) }
        solution[1] < solution[2] && solution[4] < solution[5] && solution[7] < solution[8]
    }

    /// Check if the equation `A[0]+A[1]/A[2] + A[3]+A[4]/A[5] == A[6]+A[7]/A[8]` is true
    ///
    /// This is done using algebra instead of naïve floating point arithmetic, as it's both faster AND doesn't have
    /// rounding error.
    #[inline]
    fn is_equal(solution: &[u8]) -> bool {
        unsafe { assert_unchecked(solution.len() == 9) }
        // first, unmix all fractions by rolling the whole number into each numerator.
        // a+b/c == (ac + b / c)
        // so the new numerator is ac + b
        let n1 = solution[0] as u16 * solution[2] as u16 + solution[1] as u16;
        let n2 = solution[3] as u16 * solution[5] as u16 + solution[4] as u16;
        let n3 = solution[6] as u16 * solution[8] as u16 + solution[7] as u16;

        // next, make all denominators equal by scaling by the other two denominators
        let n1 = n1 * solution[5] as u16 * solution[8] as u16;
        let n2 = n2 * solution[2] as u16 * solution[8] as u16;
        let n3 = n3 * solution[2] as u16 * solution[5] as u16;

        // note that even in the worst-case scenario (9*8+5)*7*6 we still fit in a u16, so this won't overflow

        // finally, check if the numerators are equal
        n1 + n2 == n3
    }
}
