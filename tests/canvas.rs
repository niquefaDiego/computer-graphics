mod common;

use rgraphics::color::{Rgb, Rgba};
use rgraphics::pixmap::{Pixmap};
use rgraphics::canvas::{Canvas};
use crate::common::{assert_files_equal};

#[test]
fn test_all_draw_methods() {
    let background = Rgb::from_hex(0xFFFFFF);
    let blue = Rgb::from_hex(0x0000FF);
    let red = Rgb::from_hex(0xFF0000);
    let green = Rgb::from_hex(0x00FF00);
    let purple = Rgb::from_hex(0xFF00FF);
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

    image.draw_line(3, 3, 12, 3, green);
    image.draw_line(3, 3, 3, 12, green);
    image.draw_line(12, 3, 12, 12, green);
    image.draw_line(3, 12, 12, 12, green);
    image.draw_line(3, 3, 12, 12, red);
    image.draw_line(12, 3, 3, 12, purple);

    image.draw_line(16, 31, 47, 16, purple);

    let output_file = String::from("./tests/testdata/test_all_draw_methods.out.ppm");
    rgraphics::ppm_p6::save_as_ppm_p6(&output_file, &image);
    println!("Successfully wrote output.ppm");

    let expected_file = String::from("./tests/testdata/test_all_draw_methods.expected.ppm");
    assert_files_equal(&output_file, &expected_file);
}
