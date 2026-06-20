use serde::{Deserialize, Serialize};

/// RGB color for the clock display.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ClockColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Default for ClockColor {
    fn default() -> Self {
        // Original hardcoded value from MatrixController
        ClockColor { r: 2, g: 0, b: 121 }
    }
}

impl ClockColor {
    /// Format for the `-C r,g,b` CLI flag.
    pub fn to_cli_arg(&self) -> String {
        format!("{},{},{}", self.r, self.g, self.b)
    }

    /// Parse a CSS hex string like `#0200ff` or `0200ff`.
    pub fn from_hex(hex: &str) -> Option<Self> {
        let h = hex.trim_start_matches('#');
        if h.len() != 6 {
            return None;
        }
        Some(ClockColor {
            r: u8::from_str_radix(&h[0..2], 16).ok()?,
            g: u8::from_str_radix(&h[2..4], 16).ok()?,
            b: u8::from_str_radix(&h[4..6], 16).ok()?,
        })
    }

    pub fn to_hex(&self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}

/// Full runtime configuration for the clock process.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ClockConfig {
    pub color: ClockColor,
    pub enabled: bool,
}

impl Default for ClockConfig {
    fn default() -> Self {
        ClockConfig {
            color: ClockColor::default(),
            enabled: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hex_roundtrip() {
        let c = ClockColor { r: 0xde, g: 0xad, b: 0xbe };
        assert_eq!(ClockColor::from_hex(&c.to_hex()).unwrap().r, c.r);
    }

    #[test]
    fn test_cli_arg() {
        let c = ClockColor { r: 2, g: 0, b: 121 };
        assert_eq!(c.to_cli_arg(), "2,0,121");
    }
}
