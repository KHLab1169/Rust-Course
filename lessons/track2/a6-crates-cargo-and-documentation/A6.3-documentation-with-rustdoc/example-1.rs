//! Parse temperature readings like `"21.5C"` or `"70F"`.
//!
//! Start with [`Reading::parse`]; convert with [`Reading::to_celsius`].

/// A temperature reading in its original unit.
#[derive(Debug, PartialEq)]
pub enum Reading {
    /// Degrees Celsius.
    Celsius(f64),
    /// Degrees Fahrenheit.
    Fahrenheit(f64),
}

impl Reading {
    /// Parses `"21.5C"` or `"70F"`.
    ///
    /// # Errors
    ///
    /// Returns an error if the unit is missing or the number is invalid.
    ///
    /// # Examples
    ///
    /// ```
    /// # use temps::Reading;            // hidden from the rendered docs, still compiled
    /// let r = Reading::parse("70F")?;
    /// assert_eq!(r, Reading::Fahrenheit(70.0));
    /// # Ok::<(), String>(())
    /// ```
    pub fn parse(text: &str) -> Result<Reading, String> {
        let (number, unit) = text.split_at(text.len().saturating_sub(1));
        let value: f64 = number.trim().parse().map_err(|e| format!("{text:?}: {e}"))?;
        match unit {
            "C" | "c" => Ok(Reading::Celsius(value)),
            "F" | "f" => Ok(Reading::Fahrenheit(value)),
            _ => Err(format!("{text:?}: unit must be C or F")),
        }
    }

    /// Converts to Celsius. See also [`Reading::parse`].
    pub fn to_celsius(&self) -> f64 {
        match self {
            Reading::Celsius(c) => *c,
            Reading::Fahrenheit(f) => (f - 32.0) * 5.0 / 9.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn documented_behaviour_holds() -> Result<(), String> {
        assert_eq!(Reading::parse("70F")?, Reading::Fahrenheit(70.0));
        assert!((Reading::parse("212F")?.to_celsius() - 100.0).abs() < 1e-9);
        assert!(Reading::parse("21.5K").is_err());
        Ok(())
    }
}