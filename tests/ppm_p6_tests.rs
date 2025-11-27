mod common;


#[cfg(test)]
mod tests {
	use rgraphics::ppm_p6::{load_from_ppm_p6, save_as_ppm_p6};
	use crate::common::{assert_files_equal};

	#[test]
	fn test_load_and_save_ppm_p6() {
		let in_file = "./tests/testdata/ppm_p6/0.ppm";
		let out_file = "./tests/testdata/ppm_p6/0.out.ppm";
		let pixelmap = load_from_ppm_p6(in_file);
		let pixelmap = pixelmap.expect("failed to load ppm p6 image");
		save_as_ppm_p6(out_file, &pixelmap);
		assert_files_equal(in_file, out_file);
	}
}