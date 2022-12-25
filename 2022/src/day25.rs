use wasm_bindgen::prelude::*;
fn parse(input: &str) -> Vec<i64> {
	let mut nums = Vec::new();
	for l in input.lines() {
		let mut n = 0;
		for c in l.chars() {
			n *= 5;
			n += match c {
				'2' => 2,
				'1' => 1,
				'0' => 0,
				'-' => -1,
				'=' => -2,
				_ => panic!("Invalid digit"),
			}
		}
		nums.push(n);
	}
	nums
}

fn convert(mut n: i64) -> String {
	let mut t = String::new();
	while n > 0 {
		let x = (n + 2) % 5 - 2;
		match x {
			1 => t.push('1'),
			2 => t.push('2'),
			0 => t.push('0'),
			-2 => t.push('='),
			-1 => t.push('-'),
			_ => {}
		};
		n -= x;
		n /= 5;
	}
	t.chars().rev().collect()
}

#[wasm_bindgen(js_name = day25_part_one)]
pub fn part_one(input: &str) -> Result<String, String> {
	Ok(convert(parse(input).iter().sum()))
}

#[wasm_bindgen(js_name = day25_part_two)]
pub fn part_two(_input: &str) -> Result<String, String> {
	Ok("Merry Christmas!".into())
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn test() {
		let input = crate::common::get_input(25);
		assert_eq!(part_one(&input), Ok("2=-0=1-0012-=-2=0=01".into()));
		assert_eq!(part_two(&input), Ok("Merry Christmas!".into()));
	}

	#[test]
	fn test_sample() {
		let input = crate::common::get_sample_input(25);
		assert_eq!(part_one(&input), Ok("2=-1=0".into()));
		assert_eq!(part_two(&input), Ok("Merry Christmas!".into()));
	}
}
