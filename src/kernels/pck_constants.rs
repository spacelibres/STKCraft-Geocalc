//! Standalone text PCK subset used for project data replay.
use super::text_kernel::{decimal, standalone_pool, Value};
use crate::GeoError;
use std::collections::HashMap;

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
        Ok(Self {
            pool: standalone_pool(text)?,
        })
    }

    fn positive<const N: usize>(
        &self,
        body: i32,
        attribute: &str,
    ) -> Result<Option<[f64; N]>, GeoError> {
        let Some(value) = self.pool.get(&format!("BODY{body}_{attribute}")) else {
            return Ok(None);
        };
        let items = value
            .as_list()
            .ok_or(GeoError::FrameParse("expected numeric PCK constant"))?;
        if items.len() != N {
            return Err(GeoError::FrameParse("wrong number of PCK constant values"));
        }
        let mut result = [0.0; N];
        for (slot, token) in result.iter_mut().zip(items) {
            *slot = decimal(token)?;
            if *slot <= 0.0 {
                return Err(GeoError::FrameParse("expected positive PCK constant"));
            }
        }
        Ok(Some(result))
    }

    /// Single finite positive GM in km³/s² for the exact NAIF body ID.
    pub fn checked_gm(&self, body: i32) -> Result<Option<f64>, GeoError> {
        self.positive(body, "GM").map(|x| x.map(|[gm]| gm))
    }

    /// Three finite positive semi-axes in km, in kernel order.
    pub fn checked_radii(&self, body: i32) -> Result<Option<[f64; 3]>, GeoError> {
        self.positive(body, "RADII")
    }
}
