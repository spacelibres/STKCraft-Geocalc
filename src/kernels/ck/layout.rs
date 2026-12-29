//! Structural controls in NAIF CK Required Reading, data types 1–3, 5 and 6.
//! Establish extents before pointer arithmetic or any sample-sized allocation.
use super::{CkSegment, DafFile, GeoError};

const BAD: GeoError = GeoError::BadDaf("invalid CK record or directory extent");

/// Counts and offsets have signed DAF word-address range, even on a 64-bit host.
pub(super) fn integer(value: f64) -> Result<usize, GeoError> {
    if !(0.0..=f64::from(i32::MAX)).contains(&value) || value.fract() != 0.0 {
        return Err(BAD);
    }
    Ok(value as usize)
}

pub(super) fn packet_size(subtype: usize) -> Result<usize, GeoError> {
    [8, 4, 14, 7].get(subtype).copied().ok_or(BAD)
}

/// The last partial group has no directory word. A nonempty interval
/// consumes at least one pointing, so the interval count cannot exceed n.
pub(super) fn check(
    span: usize,
    width: usize,
    n: usize,
    intervals: Option<usize>,
    controls: usize,
) -> Result<(), GeoError> {
    if n == 0 || intervals.is_some_and(|i| i == 0 || i > n) {
        return Err(BAD);
    }
    // Width is a fixed packet size (at most fourteen words). Integer
    // controls fit i32, so even their full layout fits u64 before comparison.
    let samples = n as u64 * (width as u64 + 1) + ((n - 1) / 100) as u64;
    let starts = intervals.map_or(0, |i| i as u64 + ((i - 1) / 100) as u64);
    if samples + starts + controls as u64 != span as u64 {
        return Err(BAD);
    }
    Ok(())
}

impl CkSegment {
    pub(super) fn span(&self) -> usize {
        // Every descriptor has already been checked against its own file.
        self.end - self.begin + 1
    }

    pub(super) fn controls(&self, file: &DafFile, count: usize) -> Result<Vec<f64>, GeoError> {
        if count == 0 || self.span() < count {
            return Err(BAD);
        }
        file.read_doubles(self.end - (count - 1), count)
    }

    pub(super) fn mini_directory(&self, n: usize) -> Result<usize, GeoError> {
        // n+1 lower/upper bounds, n/100 directory words, n+1 start
        // pointers, and the selection flag and count.
        let tail = 2 * (n as u64) + 4 + (n / 100) as u64;
        if n == 0 || tail >= self.span() as u64 {
            return Err(BAD);
        }
        Ok(self.end - tail as usize + 1)
    }
}

pub(super) fn mini_range(
    first: usize,
    directory: usize,
    lo: f64,
    hi: f64,
) -> Result<(usize, usize), GeoError> {
    let a = integer(lo)?;
    let b = integer(hi)?;
    // The last pointer can address the first word after the mini-segments.
    if a == 0 || b > directory - first + 1 || b.saturating_sub(a) < 4 {
        return Err(BAD);
    }
    Ok((first + (a - 1), first + (b - 2)))
}
