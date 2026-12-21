//! The F3 debug line: `hunger: 20, sat: 5, exh: 0.00/4`.
//!
//! AppleSkin 26.3 adds a `DebugScreenEntry` of its own (`appleskin:food_stats`, in the
//! section `appleskin:debug_info`) that prints the local player's hunger, saturation and
//! exhaustion from `FoodData`, the exhaustion through its own `ExhaustionHelper` so a synced
//! value shows there too. Horizon's debug overlay takes entries from mods the same way
//! (`register_debug_entries`), so the port registers the entry and fills its one line.
//!
//! The numbers are AppleSkin's, with its three `DecimalFormat` patterns: saturation and the
//! maximum exhaustion as `#.##` (trailing zeros dropped, so the maximum prints `4`), the
//! current exhaustion as `0.00`.

use crate::food;

/// The entry's id (`appleskin:food_stats`).
pub const ENTRY_ID: &str = "appleskin:food_stats";

/// `DebugInfoHudEntry.display`'s one line.
pub fn line(food_level: i32, saturation: f32, exhaustion: f32) -> String {
    format!(
        "hunger: {food_level}, sat: {}, exh: {}/{}",
        hash_decimal(saturation),
        fixed_decimal(exhaustion),
        hash_decimal(food::MAX_EXHAUSTION),
    )
}

/// Java's `DecimalFormat("0.00")`: two fraction digits, never dropped.
fn fixed_decimal(value: f32) -> String {
    special(value).map_or_else(|| format!("{:.2}", f64::from(value)), str::to_owned)
}

/// Java's `DecimalFormat("#.##")`: at most two fraction digits, trailing zeros dropped, and
/// no fraction point when nothing is left (`4.0` prints `4`, `12.8` prints `12.8`).
fn hash_decimal(value: f32) -> String {
    if let Some(special) = special(value) {
        return special.to_owned();
    }
    let fixed = fixed_decimal(value);
    let trimmed = fixed.trim_end_matches('0').trim_end_matches('.');
    if trimmed.is_empty() || trimmed == "-" {
        // `0.00` trims to `0`, so only an empty remainder needs the zero put back.
        "0".to_owned()
    } else {
        trimmed.to_owned()
    }
}

/// `DecimalFormat`'s symbols for what no number can hold: `getNaN()` and `getInfinity()`, the
/// latter with the pattern's minus sign in front when the value is negative.
fn special(value: f32) -> Option<&'static str> {
    if value.is_nan() {
        Some("\u{fffd}")
    } else if value == f32::INFINITY {
        Some("\u{221e}")
    } else if value == f32::NEG_INFINITY {
        Some("-\u{221e}")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_is_appleskins() {
        assert_eq!(line(20, 5.0, 0.0), "hunger: 20, sat: 5, exh: 0.00/4");
        assert_eq!(line(0, -1.0, 4.0), "hunger: 0, sat: -1, exh: 4.00/4");
        assert_eq!(
            line(17, 12.8, 0.845),
            "hunger: 17, sat: 12.8, exh: 0.85/4"
        );
    }

    #[test]
    fn the_two_patterns_round_as_java_does() {
        // `0.00` keeps both digits; `#.##` drops what it does not need.
        assert_eq!(fixed_decimal(0.5), "0.50");
        assert_eq!(fixed_decimal(4.0), "4.00");
        assert_eq!(hash_decimal(4.0), "4");
        assert_eq!(hash_decimal(0.0), "0");
        assert_eq!(hash_decimal(0.125), "0.12", "half to even, as Java rounds");
        assert_eq!(hash_decimal(0.135), "0.14");
        assert_eq!(hash_decimal(-0.0), "-0");
        assert_eq!(hash_decimal(19.999), "20");
    }

    #[test]
    fn the_patterns_print_javas_symbols() {
        // `DecimalFormatSymbols`' `getNaN` and `getInfinity`, as both patterns print them.
        assert_eq!(hash_decimal(f32::NAN), "\u{fffd}");
        assert_eq!(fixed_decimal(f32::NAN), "\u{fffd}");
        assert_eq!(hash_decimal(f32::INFINITY), "\u{221e}");
        assert_eq!(fixed_decimal(f32::NEG_INFINITY), "-\u{221e}");
    }
}
