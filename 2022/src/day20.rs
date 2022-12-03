use wasm_bindgen::prelude::*;

#[wasm_bindgen(js_name = day20_part_one)]
pub fn part_one(_input: &str) -> Result<String, String> {
	Err("Unimplemented".into())
}

#[wasm_bindgen(js_name = day20_part_two)]
pub fn part_two(_input: &str) -> Result<String, String> {
	Err("Unimplemented".into())
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn test() {
		let input = crate::common::get_input(20);
		assert_eq!(part_one(&input), Err("Unimplemented".into()));
		assert_eq!(part_two(&input), Err("Unimplemented".into()));
	}

	#[test]
	fn test_sample() {
		let input = crate::common::get_sample_input(20);
		assert_eq!(part_one(&input), Err("Unimplemented".into()));
		assert_eq!(part_two(&input), Err("Unimplemented".into()));
	}
}
