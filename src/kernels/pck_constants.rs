//! Standalone text PCK subset used for project data replay.
use super::text_kernel::{standalone_pool, Value};
use crate::GeoError;
use std::collections::HashMap;

/// Borrowed conversion evidence for one final numeric assignment.
/// Values can be nonpositive. Use [TextPck::checked_gm] and
/// [TextPck::checked_radii] for physical selection. Source tokens are
/// untrusted and must remain local. No source path is stored here.
#[derive(Clone, Copy)]
pub struct PckConstantRecord<'a> {
    /// Exact, case-sensitive kernel variable.
    pub name: &'a str,
    /// Canonical signed NAIF body identifier.
    pub body: i32,
    /// GM or RADII.
    pub field: &'static str,
    /// km**3/s**2 or km, respectively.
    pub unit: &'static str,
    /// Decimal spellings in source order, including exponent spelling.
    pub tokens: &'a [String],
    /// Finite binary64 words in the same order. Not proof of physical validity.
    pub values: &'a [f64],
}

/// One independently selected KPL/PCK source. Validate the source identity
/// outside this parser. Calculations using the native kernel pool keep using
/// [crate::Pck] and its own conversion and incremental assignment rules.
///
/// The bounded parser rejects incremental definitions, dates, malformed
/// records, non-finite numbers and empty data. An absent variable returns
/// `Ok(None)`. A present invalid constant returns an error so a caller cannot
/// silently fall back to a lower-priority source. See REVIEW-041.
#[derive(Clone)]
pub struct TextPck {
    pool: HashMap<String, Value>,
    numbers: HashMap<String, Vec<f64>>,
}

impl TextPck {
    /// Maximum size of a standalone source in bytes, including comments.
    pub const MAX_BYTES: usize = 16 * 1024 * 1024;

    /// Parse a single text PCK. Preserve the exact variable name and the
    /// original decimal tokens, including D exponents.
    pub fn parse_standalone(text: &str) -> Result<Self, GeoError> {
        if text.len() > Self::MAX_BYTES {
            return Err(GeoError::FrameParse("standalone PCK exceeds 16 MiB"));
        }
        if !text
            .lines()
            .map(str::trim)
            .find(|s| !s.is_empty())
            .is_some_and(|s| s.eq_ignore_ascii_case("KPL/PCK"))
        {
            return Err(GeoError::FrameParse("expected standalone KPL/PCK header"));
        }
        let mut numbers = HashMap::new();
        let mut pool = standalone_pool(text, &mut numbers)?;
        // Retain spellings only for constant candidates. Unrelated numerical
        // arrays remain available for low-level read-only inspection.
        pool.retain(|key, _| {
            key.starts_with("BODY") && (key.ends_with("_GM") || key.ends_with("_RADII"))
        });
        Ok(Self { pool, numbers })
    }

    /// Inspect a final numeric array without physical validation.
    /// A missing or nonnumeric name has no numeric array.
    pub fn array(&self, name: &str) -> Option<&[f64]> {
        self.numbers.get(name).map(Vec::as_slice)
    }

    fn record(
        &self,
        body: i32,
        field: &'static str,
        unit: &'static str,
        size: usize,
    ) -> Result<Option<PckConstantRecord<'_>>, GeoError> {
        let Some((name, item)) = self.pool.get_key_value(&format!("BODY{body}_{field}")) else {
            return Ok(None);
        };
        let tokens = item
            .as_list()
            .ok_or(GeoError::FrameParse("expected numeric PCK constant"))?;
        let values = self
            .array(name)
            .ok_or(GeoError::FrameParse("expected numeric PCK constant"))?;
        if tokens.len() != size || values.len() != size {
            return Err(GeoError::FrameParse("wrong number of PCK constant values"));
        }
        Ok(Some(PckConstantRecord {
            name,
            body,
            field,
            unit,
            tokens,
            values,
        }))
    }

    /// Borrow the final GM token and its finite word, including zero.
    pub fn gm_record(&self, body: i32) -> Result<Option<PckConstantRecord<'_>>, GeoError> {
        self.record(body, "GM", "km**3/s**2", 1)
    }

    /// Borrow the three axis tokens and words in source order.
    pub fn radii_record(&self, body: i32) -> Result<Option<PckConstantRecord<'_>>, GeoError> {
        self.record(body, "RADII", "km", 3)
    }

    /// Collect all final BODY GM and RADII fields in bytewise variable-name
    /// order. Fail the inventory on a noncanonical body ID, nonnumeric winner
    /// or incorrect arity. Individual queries still select only their own key.
    pub fn constant_records(&self) -> Result<Vec<PckConstantRecord<'_>>, GeoError> {
        let mut keys: Vec<_> = self.pool.keys().collect();
        keys.sort_unstable();
        keys.into_iter()
            .map(|key| {
                let bad = GeoError::FrameParse("noncanonical PCK body identifier");
                let (id, field) = key
                    .strip_prefix("BODY")
                    .and_then(|s| s.split_once('_'))
                    .ok_or(bad)?;
                let body = id
                    .parse::<i32>()
                    .map_err(|_| GeoError::FrameParse("noncanonical PCK body identifier"))?;
                if id != body.to_string() {
                    return Err(GeoError::FrameParse("noncanonical PCK body identifier"));
                }
                match field {
                    "GM" => self.gm_record(body),
                    "RADII" => self.radii_record(body),
                    _ => return Err(GeoError::FrameParse("invalid PCK constant name")),
                }?
                .ok_or(GeoError::FrameParse("missing PCK constant"))
            })
            .collect()
    }

    /// Single finite positive GM in km³/s² for the exact NAIF body ID.
    pub fn checked_gm(&self, body: i32) -> Result<Option<f64>, GeoError> {
        self.gm_record(body)?
            .map(positive::<1>)
            .transpose()
            .map(|v| v.map(|[gm]| gm))
    }

    /// Three finite positive semi-axes in km, in kernel order.
    pub fn checked_radii(&self, body: i32) -> Result<Option<[f64; 3]>, GeoError> {
        self.radii_record(body)?.map(positive::<3>).transpose()
    }
}

fn positive<const N: usize>(record: PckConstantRecord<'_>) -> Result<[f64; N], GeoError> {
    let values: [f64; N] = record
        .values
        .try_into()
        .map_err(|_| GeoError::FrameParse("wrong number of PCK constant values"))?;
    if values.iter().any(|v| *v <= 0.0) {
        return Err(GeoError::FrameParse("expected positive PCK constant"));
    }
    Ok(values)
}
