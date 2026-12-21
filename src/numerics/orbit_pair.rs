//! Compensated operations shared by orbital angle reductions.
#[derive(Clone, Copy)]
pub(crate) struct Pair(pub(crate) f64, pub(crate) f64);

impl Pair {
    // FastTwoSum. All callers supply a leading term larger than the tail.
    pub(crate) fn normalize(head: f64, tail: f64) -> Self {
        let sum = head + tail;
        Self(sum, tail - (sum - head))
    }

    pub(crate) fn mul(self, factor: f64) -> Self {
        let product = self.0 * factor;
        Self::normalize(product, self.0.mul_add(factor, -product) + self.1 * factor)
    }

    pub(crate) fn div(self, divisor: f64) -> Self {
        let quotient = self.0 / divisor;
        let remainder = (-quotient).mul_add(divisor, self.0) + self.1;
        Self::normalize(quotient, remainder / divisor)
    }

    pub(crate) fn add_term(self, term: Self) -> Self {
        let sum = self.0 + term.0;
        let error = term.0 - (sum - self.0);
        Self::normalize(sum, error + (self.1 + term.1))
    }
}
