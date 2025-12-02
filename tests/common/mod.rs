
pub fn assert_files_equal(file1: &str, file2: &str) {
	let content1 = std::fs::read(file1).expect("Failed to read first file");
	let content2 = std::fs::read(file2).expect("Failed to read second file");
	assert_eq!(content1, content2, "Files {} and {} are not equal", file1, file2);
}
