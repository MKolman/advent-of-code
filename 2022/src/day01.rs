use std::collections::HashSet;
use wasm_bindgen::prelude::*;

fn parse_input(input: &str) -> Vec<i64> {
	input.lines().map(|v| v.parse().unwrap()).collect()
}

#[wasm_bindgen(js_name = day01_part_one)]
pub fn part_one(input: &str) -> Result<String, String> {
	let mut set = HashSet::new();
	let vec = parse_input(input);
	for n in vec {
		if set.contains(&(2020 - n)) {
			return Ok((n * (2020 - n)).to_string());
		}
		set.insert(n);
	}
	Err("Result not found".into())
}

#[wasm_bindgen(js_name = day01_part_two)]
pub fn part_two(input: &str) -> Result<String, String> {
	let mut set = HashSet::new();
	let vec = parse_input(input);
	for (i, n) in vec.iter().enumerate() {
		for m in &vec[i + 1..vec.len()] {
			if set.contains(&(2020 - n - m)) {
				return Ok((n * m * (2020 - n - m)).to_string());
			}
		}
		set.insert(n);
	}
	Err("Result not found".into())
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn test() {
		let input = crate::common::get_input(1);
		assert_eq!(part_one(&input), Ok("787776".into()));
		assert_eq!(part_two(&input), Ok("262738554".into()));
	}
}
