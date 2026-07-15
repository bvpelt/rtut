use std::sync::atomic::{AtomicU32, Ordering};

const ABSOLUTE_ZERO_C: f64 = -273.15;
static CONVERSION_COUNT: AtomicU32 = AtomicU32::new(0);

///
/// Exercise 3: Variables and Types in Rust
/// Create a Rust program that:
///
/// - Declares a const for absolute zero in Celsius (-273.15)
/// - Declares a static counter for how many conversions have been performed (use AtomicU32)
/// - Writes a function celsius_to_fahrenheit(c: f64) -> f64 that rejects temperatures below absolute zero by returning f64::NAN
/// - Demonstrates shadowing by parsing a string "98.6" into an f64, then converting it
///
///
pub fn exercise() {
    println!("absolute zero: {}", ABSOLUTE_ZERO_C);

    let c1: String = "98.6".to_string();
    let c: f64 = c1.parse().unwrap();

    let mut i: u8 = 0;
    while i < 10 {
        let t: f64 = c + (i as f64);
        println!("Converting c: {}°C to f: {}°F", t, celsius_to_fahrenheit(t));
        println!("Conversions: {}", CONVERSION_COUNT.load(Ordering::Relaxed));
        i = i + 1;
    }

    let c: f64 = ABSOLUTE_ZERO_C - 1.0;
    println!("Converting c: {}°C to f: {}°F", c, celsius_to_fahrenheit(c));
}

///
/// Convert celcius to fahrenheit
/// - only give a valid response for temperatures above absolute zero -273.15.
///
/// # Examples
///
/// ```
/// use ex03::{celsius_to_fahrenheit};
///
/// let result = celsius_to_fahrenheit(0.0);
/// assert_eq!(result, 32.0);
/// ```
///
/// ```
/// use ex03::{celsius_to_fahrenheit};
///
/// let result = celsius_to_fahrenheit(-273.15 - 1.0);
/// assert!(result.is_nan());
/// ```
///

pub fn celsius_to_fahrenheit(c: f64) -> f64 {
    if c < ABSOLUTE_ZERO_C {
        return f64::NAN;
    }

    CONVERSION_COUNT.fetch_add(1, Ordering::Relaxed);

    return (c * 9.0 / 5.0) + 32.0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_celsius_to_fahrenheit_01() {
        let result = celsius_to_fahrenheit(0.0);
        assert_eq!(result, 32.0);
    }

    #[test]
    fn test_celsius_to_fahrenheit_02() {
        let result = celsius_to_fahrenheit(ABSOLUTE_ZERO_C - 1.0);
        assert!(result.is_nan());
    }
}
