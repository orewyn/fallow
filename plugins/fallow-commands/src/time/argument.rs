//! The values of `/time` as they are typed, and as vanilla writes them.

use alloc::format;

use orewyn::prelude::*;

/// `id` with its namespace.
pub(super) fn identifier(id: &str) -> String {
    if id.contains(':') {
        id.into()
    } else {
        format!("minecraft:{id}")
    }
}

/// The ticks that `value` stands for, as vanilla's time argument reads it: a number with
/// the unit `d`, `s`, `t` or none. `None` when `value` is no number.
///
/// # Errors
///
/// When the unit is unknown or the ticks do not fit.
pub(super) fn ticks_of(value: &str) -> Result<Option<i32>, Error> {
    let digits = value
        .find(|c: char| !c.is_ascii_digit() && c != '.' && c != '-')
        .unwrap_or(value.len());
    let (number, unit) = value.split_at(digits);
    let Ok(number) = number.parse::<f32>() else {
        return Ok(None);
    };
    let scale: f32 = match unit {
        "d" => 24_000.0,
        "s" => 20.0,
        "t" | "" => 1.0,
        // An ID can start with a digit.
        _ if unit.contains([':', '_', '/']) => return Ok(None),
        _ => return Err(Error::from(String::from("Invalid unit"))),
    };
    // Java's `Math.round`: halves go up.
    let shifted = f64::from(number * scale) + 0.5;
    if !(f64::from(i32::MIN)..f64::from(i32::MAX)).contains(&shifted) {
        return Err(Error::from(format!("Invalid integer '{value}'")));
    }
    #[allow(clippy::cast_possible_truncation, reason = "in the range of i32")]
    let towards_zero = shifted as i32;
    let below = f64::from(towards_zero) > shifted;
    Ok(Some(towards_zero - i32::from(below)))
}

/// A rate as Java writes a `float`.
pub(super) fn rate_text(rate: f32) -> String {
    if rate < 0.001 {
        let text = format!("{rate:E}");
        match text.split_once('E') {
            Some((digits, power)) if !digits.contains('.') => format!("{digits}.0E{power}"),
            _ => text,
        }
    } else {
        format!("{rate:?}")
    }
}
