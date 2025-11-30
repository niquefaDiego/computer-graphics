use crate::color::{Rgb, PaintOver, MixByQuarters};

fn sqr(x: i32) -> i32 {
	x * x
}

pub trait Canvas<C=Rgb> where C: Copy {
	/// Gets the width of the canvas, valid x coordinates are 0..width-1
	fn width(&self) -> usize;

	/// Gets the height of the canvas, valid y coordinates are 0..height-1
	fn height(&self) -> usize;

	/// No bounds checking on this method, only use if you can guarantee x and y are valid
	fn get_pixel_unsafe(&self, x: usize, y: usize) -> C;

	/// No bounds checking on this method, only use if you can guarantee x and y are valid
	fn set_pixel_unsafe(&mut self, x: usize, y: usize, color: C);
	
	/// Gets the given pixel, returns None if out of bounds
	fn get_pixel(&self, x: i32, y: i32) -> Option<C> {
		if x < 0 || y < 0 { return None; }
        if (x as usize) >= self.width() || (y as usize) >= self.height() {
			return None;
        }
		Some(self.get_pixel_unsafe(x as usize, y as usize))
	}

	/// Sets the given pixel, does nothing if out of bounds
    fn set_pixel(&mut self, x: i32, y: i32, color: C) {
		if x < 0 || y < 0 { return; }
        if (x as usize) >= self.width() && (y as usize) >= self.height() {
			return;
        }
		self.set_pixel_unsafe(x as usize, y as usize, color);
    }

	fn fill_rect<T>(&mut self, sx: i32, sy: i32, bx: i32, by: i32, color: T)
	where T: PaintOver<C> {
		let fr_y = std::cmp::max(sy, 0) as usize;
    	let fr_x = std::cmp::max(sx, 0) as usize;
        let to_y = std::cmp::min(by, (self.height()-1) as i32) as usize;
        let to_x = std::cmp::min(bx, (self.width()-1) as i32) as usize;
		for py in fr_y..=to_y {
			for px in fr_x..=to_x {
				let new_color 	= color.over(self.get_pixel_unsafe(px, py));
				self.set_pixel_unsafe(px , py , new_color);
			}
		}
	}

    /// Fills an inscribed circle within a square with top-left corner `(x, y)` and side length
    /// `size` with the specified color.
    fn fill_inscribed_circle<T>(&mut self, x: i32, y: i32, size: i32, color: T)
	where T: MixByQuarters<C> {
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

                let new_color = color.mix_by_quarters(
					self.get_pixel_unsafe(px as usize, py as usize),
					count); 
				self.set_pixel_unsafe(px	as usize, py as usize, new_color);
            }
        }
    }
}
