use {
    crate::{color::Rgb, pixmap::{Pixmap}},
    crate::canvas::Canvas,
    std::{fs::File, io::{Read, Write}},
};

/// Loads a `.ppm` file in P6 format into a `Pixmap<Rgb>`.
///
/// # Errors
///
/// Not all PPM P6 features are supported, but if the image was generated using the
/// `rgraphics::ppm_p6::save_as_ppm_p6` method then this function should work correctly.
/// - Only 255 is supported for the color value header.
/// - Comments are not supported.
pub fn load_from_ppm_p6(filename: &str) -> Result<Pixmap<Rgb>, &'static str> {
    let mut file = File::open(filename).expect("error opening file");
    let mut buf = Vec::new();
    file.read_to_end(&mut buf).expect("error reading file");
    if &buf[0..3] != b"P6\n" {
        return Err("Not a PPM P6 file");
    }

    // parse width from second line
    let second_line_start = 3;
    let Some(space_index) = 	buf[second_line_start..].iter().position(|&b| b == b' ') else {
        return Err("Invalid dimensions line in PPM P6 header, could not find space separator for dimensions");
    };
    let space_index = space_index + second_line_start;
    let Some(second_line_end) = buf[space_index+1..].iter().position(|&b| b == b'\n') else {
        return Err("Invalid dimensions line in PPM P6 header, could not find newline");
    };
    let Ok(width) = str::from_utf8(&buf[second_line_start..space_index]) else {
        return Err("Invalid width in PPM P6 header (Not an utf-8 string)");
    };
    dbg!(width);
    let Ok(width) = width.parse::<usize>() else {
        return Err("Invalid width in PPM P6 header (Not a number)");
    };
    dbg!(width);

    // parse height from second line
    let second_line_end = second_line_end + space_index+1;
    dbg!(space_index, second_line_start, second_line_end);
    let Ok(height) = str::from_utf8(&buf[space_index+1..second_line_end]) else {
        return Err("Invalid width in PPM P6 header (Not an utf-8 string)");
    };
    dbg!(height);
    let Ok(height) = height.parse::<usize>() else {
        return Err("Invalid height in PPM P6 header (Not a number)");
    };
    dbg!(height);

    let third_line_start = second_line_end + 1;
    if &buf[third_line_start..third_line_start+4] != b"255\n" {
        return Err("Invalid max color value in PPM P6 header (only 255 supported)");
    }

    let pixel_data_start = third_line_start + 4;
    let pixel_data = &buf[pixel_data_start..];
    let expected_data_length = width * height * 3;
    if pixel_data.len() != expected_data_length {
        return Err("Pixel data length does not match expected size from dimensions");
    }

    Ok (
        Pixmap::from_fn(width, height, |x, y| {
            let index = (y * width + x) * 3;
            Rgb {
                r: pixel_data[index],
                g: pixel_data[index + 1],
                b: pixel_data[index + 2],
            }
        })
    )
}

/// Saves a `Canvas<Rgb>` into a `.ppm` P6 file.
pub fn save_as_ppm_p6<T: Canvas<Rgb>>(filename: &str, canvas: &T) {
    let mut file = File::create(filename).unwrap_or_else(|_| {
        panic!("Count not create file {}", filename);
    });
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
