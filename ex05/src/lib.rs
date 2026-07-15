///
/// Challenge: Convert this C# program to idiomatic Rust. Use expressions, pattern matching, and proper error handling.
///
///
/// // C# — convert this to Rust
/// public static double Convert(double value, string from, string to)
/// {
///     double celsius = from switch
///     {
///         "F" => (value - 32.0) * 5.0 / 9.0,
///         "K" => value - 273.15,
///         "C" => value,
///         _ => throw new ArgumentException($"Unknown unit: {from}")
///     };
///     return to switch
///     {
///         "F" => celsius * 9.0 / 5.0 + 32.0,
///         "K" => celsius + 273.15,
///         "C" => celsius,
///         _ => throw new ArgumentException($"Unknown unit: {to}")
///     };
/// }
///

pub enum TempUnit {
    Celsius,
    Fahrenheit,
    Kelvin,
}

fn parse_unit(s: &str) -> Result<TempUnit, String> {
    match s {
        "C" => Ok(TempUnit::Celsius),
        "F" => Ok(TempUnit::Fahrenheit),
        "K" => Ok(TempUnit::Kelvin),
        _ => Err(format!("Unknown unit: {s}")),
    }
}

///
/// # Examples
///
/// convert a value from Fahrenheit, Kelvin, Celsius to Fahrenheit, Kelvin, Celcius
///
/// ```
/// use ex05::{convert, TempUnit};
///
/// let result = convert(32.0, TempUnit::Celsius, TempUnit::Fahrenheit);
/// assert_eq!(result, 89.6)
/// ```
///
/// ```
/// use ex05::{convert, TempUnit};
///
/// let result = ex05::convert(32.0, TempUnit::Fahrenheit, TempUnit::Celsius);
/// assert_eq!(result, 0.0)
/// ```
///
/// ```
/// use ex05::{convert, TempUnit};
///
/// let result = ex05::convert(0.0, TempUnit::Celsius, TempUnit::Kelvin);
/// assert_eq!(result, 273.15)
/// ```

pub fn convert(value: f64, from: TempUnit, to: TempUnit) -> f64 {
    let celsius = match from {
        TempUnit::Fahrenheit => (value - 32.0) * 5.0 / 9.0,
        TempUnit::Kelvin => value - 273.15,
        TempUnit::Celsius => value,
    };
    match to {
        TempUnit::Fahrenheit => celsius * 9.0 / 5.0 + 32.0,
        TempUnit::Kelvin => celsius + 273.15,
        TempUnit::Celsius => celsius,
    }
}

pub fn exercise() {
    let mut result = convert(32.0, TempUnit::Celsius, TempUnit::Fahrenheit);
    println!("Convert 32.0 celcius to {result} fahrenheit");

    result = convert(32.0, TempUnit::Fahrenheit, TempUnit::Celsius);
    println!("Convert 32.0 fahrenheit to {result} celcius");

    result = convert(0.0, TempUnit::Celsius, TempUnit::Kelvin);
    println!("Convert 0.0 celcius to {result} kelvin");

    result = convert(0.0, TempUnit::Kelvin, TempUnit::Kelvin);
    println!("Convert 0.0 kelvin to {result} kelvin");
}
