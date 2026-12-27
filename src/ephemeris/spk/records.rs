//! Evaluate an already selected record without opening a kernel.
//!
//! The caller owns provenance, directory and segment checks, coverage, frame,
//! units and window selection. No target chaining, corrections or transforms.
//! Layouts follow the [NAIF SPK Required Reading](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/spk.html)
//! sections for types 2, 3, 9 and 13.

use super::{
    chebyshev, chebyshev_with_derivative, hermite_irregular, lagrange_irregular, GeoError,
};

/// Resource bound in binary64 words, including midpoint and radius.
/// An implementation limit, not a limit in the file format.
pub const MAX_RECORD_WORDS: usize = 2 + 6 * 4096;

/// Three values in the input units and their rates per ET second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Triplet {
    /// Components in source order, e.g. km for SPK.
    pub values: [f64; 3],
    /// Derived or independently stored rates, e.g. km/s for SPK.
    pub rates: [f64; 3],
}

impl Triplet {
    fn checked(self) -> Result<Self, GeoError> {
        if self.values.iter().chain(&self.rates).all(|x| x.is_finite()) {
            Ok(self)
        } else {
            Err(GeoError::BadDaf("nonfinite record evaluation"))
        }
    }
}

/// A type 2 or 3 directory selection for one ET in a closed SPK segment.
/// The caller verifies the directory's size and reads the indicated record
/// from the same segment. A detached record has no such coverage evidence.
#[derive(Clone, Copy, Debug)]
pub struct ChebyshevSelection {
    index: usize,
    et: f64,
    begin: f64,
    end: f64,
    radius: f64,
    edge_limit: f64,
}

impl ChebyshevSelection {
    /// Select a record using INIT and INTLEN in seconds, record count N,
    /// requested ET and the segment descriptor's ET range (seconds past J2000).
    /// The descriptor is always strict. The NAIF SPKW02/SPKW03 writer bound
    /// applies only to the difference between descriptor and directory edges.
    pub fn new(
        init: f64,
        interval: f64,
        count: usize,
        et: f64,
        coverage: std::ops::RangeInclusive<f64>,
    ) -> Result<Self, GeoError> {
        let (first, last) = (*coverage.start(), *coverage.end());
        if !first.is_finite()
            || !last.is_finite()
            || !et.is_finite()
            || !coverage.contains(&et)
            || !init.is_finite()
            || !interval.is_finite()
            || interval <= 0.
            || count == 0
            || count > i32::MAX as usize
        {
            return Err(GeoError::BadDaf("invalid Chebyshev selection"));
        }
        let stop = init + count as f64 * interval;
        let location = (et - init) / interval;
        let allowance = 1e-13 * first.abs().max(last.abs());
        if !stop.is_finite()
            || !location.is_finite()
            || init - first > allowance
            || last - stop > allowance
        {
            return Err(GeoError::BadDaf("outside Chebyshev directory"));
        }
        let index = location.floor().clamp(0., (count - 1) as f64) as usize;
        Ok(Self {
            index,
            et,
            begin: init + index as f64 * interval,
            end: init + (index + 1) as f64 * interval,
            radius: 0.5 * interval,
            // Also bound any gap at an interior record edge on the scale
            // of the full directory. This guard never changes ET or a result.
            edge_limit: allowance.max(1e-13 * init.abs().max(stop.abs())),
        })
    }

    /// Zero-based index in the verified segment.
    pub fn index(self) -> usize {
        self.index
    }

    /// Evaluate the selected record at the original ET. Never round the
    /// query to a record endpoint. See [`chebyshev_record`] for layout.
    pub fn evaluate(self, data_type: i32, record: &[f64]) -> Result<Triplet, GeoError> {
        evaluate_chebyshev(data_type, record, self.et, Some(self))
    }
}

/// Evaluate one detached type 2 or 3 record at ET seconds past J2000.
/// Layout: midpoint, positive radius (both seconds), then three equal-length
/// coefficient series, followed for type 3 by three independent rate series.
/// Type 2 differentiates and applies the inverse radius. This also works
/// for angular series in radians when the caller supplies the same layout.
/// Rejects malformed, nonfinite or oversized records and extrapolation.
/// For a verified SPK directory use [`ChebyshevSelection`] instead.
pub fn chebyshev_record(data_type: i32, record: &[f64], et: f64) -> Result<Triplet, GeoError> {
    evaluate_chebyshev(data_type, record, et, None)
}

fn evaluate_chebyshev(
    data_type: i32,
    record: &[f64],
    et: f64,
    selected: Option<ChebyshevSelection>,
) -> Result<Triplet, GeoError> {
    let components = match data_type {
        2 => 3,
        3 => 6,
        other => return Err(GeoError::UnsupportedType(other)),
    };
    let [midpoint, radius, series @ ..] = record else {
        return Err(GeoError::BadDaf("missing Chebyshev header"));
    };
    if record.len() > MAX_RECORD_WORDS
        || series.is_empty()
        || series.len() % components != 0
        || *radius <= 0.0
        || !et.is_finite()
        || !record.iter().all(|x| x.is_finite())
    {
        return Err(GeoError::BadDaf("invalid Chebyshev record"));
    }
    let start = midpoint - radius;
    let end = midpoint + radius;
    // Directory and record endpoints can round differently. Only a matching
    // fixed-interval record can rely on the directory beyond its own bounds.
    let covered = (start..=end).contains(&et)
        || selected.is_some_and(|slot| {
            *radius == slot.radius
                && (slot.begin..=slot.end).contains(midpoint)
                && start - et <= slot.edge_limit
                && et - end <= slot.edge_limit
        });
    if !start.is_finite() || !end.is_finite() || !covered {
        return Err(GeoError::BadDaf("outside Chebyshev record"));
    }
    // Closed ET endpoints can normalize beyond ±1 in binary64. Preserve
    // the original kernel arithmetic after checking the actual ET interval.
    let tau = (et - midpoint) / radius;
    if !tau.is_finite() {
        return Err(GeoError::BadDaf("nonfinite Chebyshev argument"));
    }
    let width = series.len() / components;
    let mut out = Triplet {
        values: [0.; 3],
        rates: [0.; 3],
    };
    let mut blocks = series.chunks_exact(width);
    for (value, rate) in out.values.iter_mut().zip(&mut out.rates) {
        let coefficients = blocks.next().ok_or(GeoError::BadDaf("missing series"))?;
        if data_type == 2 {
            let (position, derivative) = chebyshev_with_derivative(coefficients, tau);
            *value = position;
            *rate = derivative / radius;
        } else {
            *value = chebyshev(coefficients, tau);
        }
    }
    for (rate, coefficients) in out.rates.iter_mut().zip(blocks) {
        *rate = chebyshev(coefficients, tau);
    }
    out.checked()
}

/// Select a zero-based type 9 or 13 window in a complete, increasing table
/// of ET seconds past J2000. Width is the number of states, not the degree.
/// For an even width an exact interior epoch closes the bracket. For an odd
/// width equal binary64 distances select the later node. Clamp at the ends.
/// The table must bracket the query. At most 2,000,000 epochs and 64 nodes
/// are accepted. These bounds limit work independently of the file format.
pub fn window_start(epochs: &[f64], width: usize, et: f64) -> Result<usize, GeoError> {
    if epochs.len() > 2_000_000 {
        return Err(GeoError::BadDaf("SPK epoch table exceeds work limit"));
    }
    window_in_block(epochs, 0, epochs.len(), width, et)
}

// The kernel's directory supplies a bracketing block with its absolute
// zero-based offset. Never clamp to a directory block instead of the segment.
pub(super) fn window_in_block(
    epochs: &[f64],
    offset: usize,
    count: usize,
    width: usize,
    et: f64,
) -> Result<usize, GeoError> {
    let (Some(&first), Some(&last)) = (epochs.first(), epochs.last()) else {
        return Err(GeoError::BadDaf("empty SPK epoch table"));
    };
    if !(1..=64).contains(&width)
        || width > count
        || offset > count
        || epochs.len() > count - offset
        || !et.is_finite()
        || !(first..=last).contains(&et)
        || !epochs.iter().all(|x| x.is_finite())
        || !epochs.windows(2).all(|pair| pair[0] < pair[1])
    {
        return Err(GeoError::BadDaf("invalid SPK window selection"));
    }
    let hi = epochs.partition_point(|&t| t < et);
    let anchor = if hi == 0 {
        offset
    } else {
        let lo = hi - 1;
        let later = width % 2 == 1 && (et - epochs[lo]).abs() >= (et - epochs[hi]).abs();
        offset + lo + usize::from(later)
    };
    Ok(anchor.saturating_sub((width - 1) / 2).min(count - width))
}

/// Evaluate one caller-selected window at ET seconds past J2000.
/// `states` has one [x, y, z, vx, vy, vz] row (km, km/s) per increasing
/// epoch. Type 9 interpolates all six columns independently (1–64 samples).
/// Type 13 uses the last three columns as derivatives (1–33 samples).
/// These are work bounds, not accuracy guarantees for high degrees.
/// The query must be inside the supplied epochs. All data must be finite.
pub fn sampled_window(
    data_type: i32,
    epochs: &[f64],
    states: &[f64],
    et: f64,
) -> Result<Triplet, GeoError> {
    let (Some(&first), Some(&last)) = (epochs.first(), epochs.last()) else {
        return Err(GeoError::BadDaf("empty state window"));
    };
    sampled_window_in_segment(data_type, epochs, states, et, first..=last)
}

/// Evaluate a selected window with explicit segment coverage in ET seconds.
/// The caller verifies the segment and selects the nearest node for degree-one
/// type 13. Its position and velocity define a line over the assigned interval.
/// The query must lie inside the supplied segment, and also inside the node
/// span for every other window. The units and work limits are those of
/// [`sampled_window`]. This function does not select a segment or a node.
pub fn sampled_window_in_segment(
    data_type: i32,
    epochs: &[f64],
    states: &[f64],
    et: f64,
    coverage: std::ops::RangeInclusive<f64>,
) -> Result<Triplet, GeoError> {
    let limit = match data_type {
        9 => 64,
        13 => 33,
        other => return Err(GeoError::UnsupportedType(other)),
    };
    let (Some(&first), Some(&last)) = (epochs.first(), epochs.last()) else {
        return Err(GeoError::BadDaf("empty state window"));
    };
    let linear = data_type == 13 && epochs.len() == 1;
    if epochs.len() > limit
        || states.len() != epochs.len() * 6
        || !et.is_finite()
        || !coverage.start().is_finite()
        || !coverage.end().is_finite()
        || !coverage.contains(&et)
        || (!linear && !(first..=last).contains(&et))
        || !epochs.iter().chain(states).all(|x| x.is_finite())
        || !epochs.windows(2).all(|pair| pair[0] < pair[1])
    {
        return Err(GeoError::BadDaf("invalid sampled state window"));
    }
    let mut out = Triplet {
        values: [0.; 3],
        rates: [0.; 3],
    };
    let rows = states.chunks_exact(6);
    if data_type == 13 {
        for (axis, (value, rate)) in out.values.iter_mut().zip(&mut out.rates).enumerate() {
            let pairs: Vec<_> = rows
                .clone()
                .flat_map(|row| [row[axis], row[axis + 3]])
                .collect();
            (*value, *rate) = hermite_irregular(epochs, &pairs, et)?;
        }
    } else {
        for (col, value) in out.values.iter_mut().chain(&mut out.rates).enumerate() {
            *value = lagrange_irregular(epochs, rows.clone().map(|row| row[col]).collect(), et)?;
        }
    }
    out.checked()
}
