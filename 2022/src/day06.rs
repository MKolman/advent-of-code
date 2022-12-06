use std::collections::HashSet;

use wasm_bindgen::prelude::*;
fn solve(input: &str, n: usize) -> Result<String, String> {
	let chars: Vec<_> = input.chars().collect();
	let r = chars
		.iter()
		.enumerate()
		.position(|(i, _)| HashSet::<&char>::from_iter(&chars[i..i + n]).len() == n);
	match r {
		None => Err("No result found".to_string()),
		Some(m) => Ok((m + n).to_string()),
	}
}

#[wasm_bindgen(js_name = day06_part_one)]
pub fn part_one(input: &str) -> Result<String, String> {
	solve(input, 4)
}

#[wasm_bindgen(js_name = day06_part_two)]
pub fn part_two(input: &str) -> Result<String, String> {
	solve(input, 14)
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn test() {
		let input = crate::common::get_input(6);
		assert_eq!(part_one(&input), Ok("1655".into()));
		assert_eq!(part_two(&input), Ok("2665".into()));
	}

	#[test]
	fn test_sample() {
		let input = crate::common::get_sample_input(6);
		assert_eq!(part_one(&input), Ok("7".into()));
		assert_eq!(part_two(&input), Ok("19".into()));
	}
}
