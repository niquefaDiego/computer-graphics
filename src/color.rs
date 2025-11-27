#[derive(Clone, Copy)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl std::fmt::Display for Rgb {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }
}

impl Rgb {
    pub fn to_hex(&self) -> i32 {
        ((self.r as i32) << 16) | ((self.g as i32) << 8) | (self.b as i32)
    }

    pub fn from_hex(hex: i32) -> Self {
        Rgb {
            r: ((hex >> 16) & 0xFF) as u8,
            g: ((hex >> 8) & 0xFF) as u8,
            b: (hex & 0xFF) as u8,
        }
    }

    pub fn merge(base: Rgb, base_weight: usize, overlay: Rgb, overlay_weight: usize) -> Rgb {
        let total_weight = base_weight + overlay_weight;
        Rgb {
            r: ((base.r as usize * base_weight + overlay.r as usize * overlay_weight) / total_weight) as u8,
            g: ((base.g as usize * base_weight + overlay.g as usize * overlay_weight) / total_weight) as u8,
            b: ((base.b as usize * base_weight + overlay.b as usize * overlay_weight) / total_weight) as u8,
        }
    }
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn test_rgb_hex_conversion() {
		// Color -> Hexadecimal
		let color = Rgb { r: 18, g: 52, b: 86 };
		let hex = color.to_hex();
		assert_eq!(hex, 0x123456);
		// Hexadecimal -> Color
		let converted_color = Rgb::from_hex(hex);
		assert_eq!(converted_color.r, color.r);
		assert_eq!(converted_color.g, color.g);
		assert_eq!(converted_color.b, color.b);
	}
}