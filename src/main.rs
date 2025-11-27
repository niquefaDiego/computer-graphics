
pub mod canvas;
pub mod color;
pub mod pixmap;
pub mod ppm_p6;

use color::{Rgb, Rgba};
use pixmap::{Pixmap};
use canvas::{Canvas};

fn main() {
    let background = Rgb::from_hex(0xFFFFFF);
    let blue = Rgb::from_hex(0x0000FF);
    let dark_gray = Rgb::from_hex(0xA0A0A0);
    let light_gray = Rgb::from_hex(0xE0E0E0);

    let h = 4;
    let w = 4;
    let tile_size = 16;
    let mut image = Pixmap::new(
		h*tile_size,
		w*tile_size, 
		background);

    for y in 0..h {
        for x in 0..w {
			let gray_color = if ((x+y) % 2) == 0 { dark_gray } else { light_gray };
			image.fill_rect(
				x*tile_size,
				y*tile_size, 
				(x+1)*tile_size - 1,
				(y+1)*tile_size - 1,
				gray_color);
            image.fill_inscribed_circle(
                x*tile_size,
                y*tile_size,
                y*w+x+1,
                blue);
        }
    }

	let red_translucent = Rgba::from_hex(0xFF_00_00_7F);
	image.fill_rect(25, 41, 40, 55, red_translucent);

    crate::ppm_p6::save_as_ppm_p6("output.out.ppm", &image);
    println!("Successfully wrote output.ppm");
}
