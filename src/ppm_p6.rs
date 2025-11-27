use {
	crate::pixmap::{Canvas, Pixmap},
	std::{fs::File, io::Write},
};

pub fn load_from_ppm_p6(filename: &str) -> Option<Pixmap> {
	todo!("implement this method");
	let mut file = File::open(filename).expect("error opening file");
	/*Some(Self {
		width: 0,
		height: 0,
		data: vec![]
	})*/
}

pub fn save_as_ppm_p6<T: Canvas>(filename: &str, canvas: &T) {
	let mut file = File::create(filename).expect("error creating file");
	file.write(format!("P6\n{} {}\n255\n", canvas.width(), canvas.height()).as_bytes())
		.expect("error writing header");
	for y in 0..canvas.height() {
		for x in 0..canvas.width() {
			let pixel = canvas.get_pixel_unsafe(x, y);
			file.write(&[pixel.r, pixel.g, pixel.b])
				.expect("error writing pixel data");
		}
	}
	println!("Saved PPM P6 image to {}", filename);
}