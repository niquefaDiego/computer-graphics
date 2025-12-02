use crate::canvas::Canvas;

pub struct Pixmap<T> {
    width: usize,
    height: usize,
    data: Vec<T>,
}

pub struct PixmapSlice<'a, T> {
	sx: usize,
	sy: usize,
	width: usize,
	height: usize,
	data: &'a mut [T],
}

// ---------- Pixmap implementation ----------

impl<C> Canvas<C> for Pixmap<C> where C: Copy {
	fn width(&self) -> usize { self.width }
    fn height(&self) -> usize { self.height }

	fn get_pixel_unsafe(&self, x: usize, y: usize) -> C {
		self.data[y * self.width + x]
    }

	fn set_pixel_unsafe(&mut self, x: usize, y: usize, color: C) {
		self.data[y * self.width + x] = color;
    }
}

impl<C> Pixmap<C> where C: Copy {
    /// Instantiates a new pixel map with `width * height` pixels initialized with the given
    /// `color`.
    ///
    /// # Examples
    /// ```
    /// use rgraphics::color::{Rgb};
    /// use rgraphics::pixmap::{Pixmap};
    ///
    /// let pixel_map = Pixmap::new(10, 10, Rgb::from_hex(0xFF0000));
    /// ```
    pub fn new(width: i32, height: i32, background: C) -> Self {
        assert!(width > 0 && height > 0, "dimensions must be positive");
        assert!(width <= 10000 && height <= 10000, "dimensions too large");
		assert!((width as usize) < usize::MAX / (height as usize), "dimensions too large");
		Pixmap {
            width: width as usize,
            height: height as usize,
            data: vec![background; (width as usize) * (height as usize)],
        }
    }

	pub fn from_fn(width: usize, height: usize, f: impl Fn(usize, usize) -> C) -> Self {
		assert!(width > 0 && height > 0, "dimensions must be positive");
		assert!(width <= 10000 && height <= 10000, "dimensions too large");
		assert!(width < usize::MAX / height, "dimensions too large");
		let mut data = Vec::with_capacity(width * height);
		for y in 0..height {
			for x in 0..width {
				data.push(f(x, y));
			}
		}
		Pixmap {
			width,
			height,
			data,
		}
	}

	pub fn slice<'a>(&'a mut self, sx: usize, sy: usize, width: usize, height: usize) -> PixmapSlice<'a, C> {
		assert!(sx + width <= self.width, "slice out of bounds");
		assert!(sy + height <= self.height, "slice out of bounds");
		PixmapSlice {
			sx,
			sy,
			width,
			height,
			data: &mut self.data
		}
	}
}

// ---------- PixmapSlice implementation ----------

impl<C> Canvas<C> for PixmapSlice<'_, C> where C: Copy {
	fn width(&self) -> usize { self.width }
	fn height(&self) -> usize { self.height }

	fn get_pixel_unsafe(&self, x: usize, y: usize) -> C {
		self.data[(self.sy + y) * (self.sx + self.width) + (self.sx + x)]
	}

	fn set_pixel_unsafe(&mut self, x: usize, y: usize, color: C) {
		self.data[(self.sy + y) * (self.sx + self.width) + (self.sx + x)] = color;
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::color::{Rgb};

	#[test]
	#[should_panic(expected = "dimensions must be positive")]
	fn new_zero_height_panics() {
		Pixmap::new(10, 0, Rgb::from_hex(0x000000));
	}
	
	#[test]
	#[should_panic(expected = "dimensions must be positive")]
	fn new_zero_width_panics() {
		Pixmap::new(0, 10, Rgb::from_hex(0x000000));
	}

	#[test]
	#[should_panic(expected = "dimensions too large")]
	fn new_large_dimensions_panics() {
		Pixmap::new(100000, 100000, Rgb::from_hex(0x000000));
	}

	#[test]
	fn new_valid_dimensions_succeeds() {
		let img = Pixmap::new(100, 200, Rgb::from_hex(0x000000));
		assert_eq!(img.width(), 100);
		assert_eq!(img.height(), 200);
	}
}
