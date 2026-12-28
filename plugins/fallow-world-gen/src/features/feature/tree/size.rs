//! How wide a tree needs free space at each height.

use crate::features::provider::int_or;
use crate::math::java;
use serde_json::Value;

use crate::data::DataError;
use crate::features::provider::{bad, type_of};

/// The size of a tree, in two or three layers. Two layers are three whose middle is the upper.
pub struct Size {
    limit: i32,
    upper_limit: i32,
    lower: i32,
    middle: i32,
    upper: i32,
    /// `min_clipped_height`.
    pub min_clipped_height: Option<i32>,
}

impl Size {
    pub(super) fn parse(v: &Value) -> Result<Self, DataError> {
        let (upper_limit, middle) = match type_of(v) {
            "two_layers_feature_size" => (0, int_or(v, "upper_size", 1)),
            "three_layers_feature_size" => {
                (int_or(v, "upper_limit", 1), int_or(v, "middle_size", 1))
            }
            other => return Err(bad(format!("feature size {other}"))),
        };
        Ok(Self {
            limit: int_or(v, "limit", 1),
            upper_limit,
            lower: int_or(v, "lower_size", 0),
            middle,
            upper: int_or(v, "upper_size", 1),
            min_clipped_height: v
                .get("min_clipped_height")
                .and_then(Value::as_i64)
                .map(java::l2i),
        })
    }

    /// The radius of the tree at a height.
    #[must_use]
    pub fn at_height(&self, tree_height: i32, yo: i32) -> i32 {
        if yo < self.limit {
            self.lower
        } else if yo >= tree_height - self.upper_limit {
            self.upper
        } else {
            self.middle
        }
    }
}
