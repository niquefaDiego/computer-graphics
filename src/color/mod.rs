use {
    std::fmt,
};

#[derive(Clone, Copy)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Clone, Copy)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

pub trait PaintOver<T> {
    fn over(&self, background: T) -> T;
}

pub trait MixByQuarters<T> {
    /// Mixes self with other by given weights.
    /// weight_self: 0..4
    /// weight_other = 4 - weight_self
    fn mix_by_quarters(&self, other: T, weight_self: usize) -> T;
}

// ---------- Rgb implementation ----------

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }
}

impl fmt::Debug for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }
}

impl PaintOver<Rgb> for Rgb {
    fn over(&self, _: Rgb) -> Rgb {
        *self
    }
}

impl MixByQuarters<Rgb> for Rgb {
    fn mix_by_quarters(&self, other: Rgb, weight_self: usize) -> Rgb {
        let weight_other = 4 - weight_self;
        Rgb {
            r: ((self.r as usize * weight_self + other.r as usize * weight_other) / 4) as u8,
            g: ((self.g as usize * weight_self + other.g as usize * weight_other) / 4) as u8,
            b: ((self.b as usize * weight_self + other.b as usize * weight_other) / 4) as u8,
        }
    }
}

impl Rgb {
    pub fn to_hex(&self) -> u32 {
        ((self.r as u32) << 16) | ((self.g as u32) << 8) | (self.b as u32)
    }

    pub fn from_hex(hex: u32) -> Self {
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

// ---------- Rgba implementation ----------

impl fmt::Display for Rgba {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02X}{:02X}{:02X}{:02X}", self.r, self.g, self.b, self.a)
    }
}

impl fmt::Debug for Rgba {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02X}{:02X}{:02X}{:02X}", self.r, self.g, self.b, self.a)
    }
}

impl PaintOver<Rgb> for Rgba {
    fn over(&self, background: Rgb) -> Rgb {
        let alpha = self.a as usize;
        let inv_alpha = 255 - alpha;
        Rgb {
            r: ((self.r as usize * alpha + background.r as usize * inv_alpha) / 255) as u8,
            g: ((self.g as usize * alpha + background.g as usize * inv_alpha) / 255) as u8,
            b: ((self.b as usize * alpha + background.b as usize * inv_alpha) / 255) as u8,
        }
    }
}

impl MixByQuarters<Rgb> for Rgba {
    fn mix_by_quarters(&self, other: Rgb, weight_self: usize) -> Rgb {
        let d = 4 * 255;
        // alpha for self: a / d
        let a = weight_self * self.a as usize;
        // inverse alpha for other: ai / d
        let ai = d - a;
        Rgb {
            r: ((self.r as usize * a + other.r as usize * ai) / d) as u8,
            g: ((self.g as usize * a + other.g as usize * ai) / d) as u8,
            b: ((self.b as usize * a + other.b as usize * ai) / d) as u8,
        }
    }
}

impl Rgba {
    pub fn to_hex(&self) -> u32 {
        ((self.r as u32) << 24) | ((self.g as u32) << 16) | ((self.b as u32) << 8) | (self.a as u32)
    }

    pub fn from_hex(hex: u32) -> Self {
        Rgba {
            r: ((hex >> 24) & 0xFF) as u8,
            g: ((hex >> 16) & 0xFF) as u8,
            b: ((hex >> 8) & 0xFF) as u8,
            a: (hex & 0xFF) as u8,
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

    #[test]
    fn test_rgba_hex_conversion() {
        // Color -> Hexadecimal
        let color = Rgba { r: 18, g: 52, b: 86, a: 120 };
        let hex = color.to_hex();
        assert_eq!(hex, 0x12345678);
        // Hexadecimal -> Color
        let converted_color = Rgba::from_hex(hex);
        assert_eq!(converted_color.r, color.r);
        assert_eq!(converted_color.g, color.g);
        assert_eq!(converted_color.b, color.b);
        assert_eq!(converted_color.a, color.a);
    }
}
