use crate::color::{Rgb};

pub struct Pixmap {
    width: usize,
    height: usize,
    data: Vec<Rgb>,
}

pub struct PixmapSlice<'a> {
	sx: usize,
	sy: usize,
	bx: usize,
	by: usize,
	width: usize,
	height: usize,
	data: &'a mut [Rgb],
}

fn sqr(x: i32) -> i32 {
	x * x
}

pub trait Canvas {
	fn width(&self) -> usize;
	fn height(&self) -> usize;
	// No bounds checking on this method, only use if you can guarantee x and y are valid
	fn get_pixel_unsafe(&self, x: usize, y: usize) -> Rgb;
	/// No bounds checking on this method, only use if you can guarantee x and y are valid
	fn set_pixel_unsafe(&mut self, x: usize, y: usize, color: Rgb);
	
	fn get_pixel(&self, x: i32, y: i32) -> Option<Rgb> {
		if x < 0 || y < 0 { return None; }
        if (x as usize) >= self.width() || (y as usize) >= self.height() {
			return None;
        }
		Some(self.get_pixel_unsafe(x as usize, y as usize))
	}

    fn set_pixel(&mut self, x: i32, y: i32, color: Rgb) {
		if x < 0 || y < 0 { return; }
        if (x as usize) >= self.width() && (y as usize) >= self.height() {
			return;
        }
		self.set_pixel_unsafe(x as usize, y as usize, color);
    }

	fn fill_rect(&mut self, sx: i32, sy: i32, bx: i32, by: i32, color: Rgb) {
		let fr_y = std::cmp::max(sy, 0) as usize;
    	let fr_x = std::cmp::max(sx, 0) as usize;
        let to_y = std::cmp::min(by, (self.height()-1) as i32) as usize;
        let to_x = std::cmp::min(bx, (self.width()-1) as i32) as usize;
		for py in fr_y..=to_y {
			for px in fr_x..=to_x {
				self.set_pixel_unsafe(px , py , color);
			}
		}
	}

    /// Fills an inscribed circle within a square with top-left corner `(x, y)` and side length
    /// `size` with the specified color.
    fn fill_inscribed_circle(&mut self, x: i32, y: i32, size: i32, color: Rgb) {
        let size = size as i32;
        let fr_y = std::cmp::max(y, 0);
    	let fr_x = std::cmp::max(x, 0);
        let to_y = std::cmp::min(y+size, self.height() as i32);
        let to_x = std::cmp::min(x+size, self.width() as i32);
        let threshold = 4 * size * size; // (4*radius)^2, radius = size/2
        for py in fr_y..to_y {
            for px in fr_x..to_x {
                let mut count: usize = 0;

                let dx = sqr(4*x+2*size - 4*px - 1);
                let dy = sqr(4*y+2*size - 4*py - 1);
                if dx + dy <= threshold { count += 1; }

                let dx = sqr(4*x+2*size - 4*px - 1);
                let dy = sqr(4*y+2*size - 4*py - 3);
                if dx + dy <= threshold { count += 1; }

                let dx = sqr(4*x+2*size - 4*px - 3);
                let dy = sqr(4*y+2*size - 4*py - 1);
                if dx + dy <= threshold { count += 1; }

                let dx = sqr(4*x+2*size - 4*px - 3);
                let dy = sqr(4*y+2*size - 4*py - 3);
                if dx + dy <= threshold { count += 1; }

                let new_color = Rgb::merge(
					self.get_pixel_unsafe(px as usize, py as usize),
					4-count, 
					color, 
					count); 
				self.set_pixel_unsafe(px	as usize, py as usize, new_color);
            }
        }
    }
}

impl Canvas for Pixmap {
	fn width(&self) -> usize { self.width }
    fn height(&self) -> usize { self.height }

	fn get_pixel_unsafe(&self, x: usize, y: usize) -> Rgb {
		self.data[y * self.width + x]
    }

	fn set_pixel_unsafe(&mut self, x: usize, y: usize, color: Rgb) {
		self.data[y * self.width + x] = color;
    }
}

#[allow(dead_code)]
impl Pixmap {
    pub fn new(width: i32, height: i32, background: Rgb) -> Self {
        assert!(width > 0 && height > 0, "dimensions must be positive");
        assert!(width <= 10000 && height <= 10000, "dimensions too large");
		assert!((width as usize) < usize::MAX / (height as usize), "dimensions too large");
		Pixmap {
            width: width as usize,
            height: height as usize,
            data: vec![background; (width as usize) * (height as usize)],
        }
    }
}

#[cfg(test)]
mod tests {
	use super::*;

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