use wasm_bindgen::prelude::*;

fn parse_input(input: &str) -> Vec<(char, char)> {
	input
		.lines()
		.map(|l| (l.chars().next().unwrap(), l.chars().nth(2).unwrap()))
		.collect()
}

#[wasm_bindgen(js_name = day02_part_one)]
pub fn part_one(input: &str) -> Result<String, String> {
	let data = parse_input(input);
	let mut result = 0;
	for (a, x) in data {
		result += match (a, x) {
			('A', 'X') => 3,
			('A', 'Y') => 6,
			('A', 'Z') => 0,
			('B', 'X') => 0,
			('B', 'Y') => 3,
			('B', 'Z') => 6,
			('C', 'X') => 6,
			('C', 'Y') => 0,
			('C', 'Z') => 3,
			_ => return Err("Unknown move combination".into()),
		};
		result += match x {
			'X' => 1,
			'Y' => 2,
			'Z' => 3,
			_ => return Err("Unknown move".into()),
		}
	}
	Ok(result.to_string())
}

#[wasm_bindgen(js_name = day02_part_two)]
pub fn part_two(input: &str) -> Result<String, String> {
	let data = parse_input(input);
	let mut result = 0;
	for (a, x) in data {
		result += match (a, x) {
			('A', 'X') => 3,
			('A', 'Y') => 1,
			('A', 'Z') => 2,
			('B', 'X') => 1,
			('B', 'Y') => 2,
			('B', 'Z') => 3,
			('C', 'X') => 2,
			('C', 'Y') => 3,
			('C', 'Z') => 1,
			_ => return Err("Unknown move combination".into()),
		};
		result += match x {
			'X' => 0,
			'Y' => 3,
			'Z' => 6,
			_ => return Err("Unknown move".into()),
		}
	}
	Ok(result.to_string())
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn test() {
		let input = crate::common::get_input(2);
		assert_eq!(part_one(&input), Ok("14827".into()));
		assert_eq!(part_two(&input), Ok("13889".into()));
	}

	#[test]
	fn test_sample() {
		let input = crate::common::get_sample_input(2);
		assert_eq!(part_one(&input), Ok("15".into()));
		assert_eq!(part_two(&input), Ok("12".into()));
	}
}
