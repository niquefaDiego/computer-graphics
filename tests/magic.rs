mod common;

#[test]
fn my_integration_test() {
	common::setup();
	assert_eq!(2 + 2, 4);
}