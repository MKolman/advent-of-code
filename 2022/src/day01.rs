use wasm_bindgen::prelude::*;

fn parse_input(input: &str) -> Vec<i64> {
	let mut result = Vec::new();
	let mut cnt = 0;
	for l in input.lines() {
		if let Ok(n) = l.parse::<i64>() {
			cnt += n;
		} else {
			result.push(cnt);
			cnt = 0;
		}
	}
	result.push(cnt);
	result.sort_unstable();
	result
}

#[wasm_bindgen(js_name = day01_part_one)]
pub fn part_one(input: &str) -> Result<String, String> {
	let data = parse_input(input);
	Ok(data.last().unwrap().to_string())
}

#[wasm_bindgen(js_name = day01_part_two)]
pub fn part_two(input: &str) -> Result<String, String> {
	let data = parse_input(input);
	let result: i64 = data[data.len() - 3..].iter().sum();
	Ok(result.to_string())
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn test() {
		let input = crate::common::get_input(1);
		assert_eq!(part_one(&input), Ok("69206".into()));
		assert_eq!(part_two(&input), Ok("197400".into()));
	}

	#[test]
	fn test_sample() {
		let input = crate::common::get_sample_input(1);
		assert_eq!(part_one(&input), Ok("24000".into()));
		assert_eq!(part_two(&input), Ok("45000".into()));
	}
}
