use wasm_bindgen::prelude::*;

#[wasm_bindgen(js_name = day10_part_one)]
pub fn part_one(input: &str) -> Result<String, String> {
	let mut x = 1;
	let mut c = 1;
	let mut result = 0;
	let keys = vec![20, 60, 100, 140, 180, 220];
	for mut l in input.lines().map(|l| l.split_whitespace()) {
		match (l.next(), l.next()) {
			(Some("noop"), _) => c += 1,
			(Some("addx"), Some(n)) => {
				if keys.contains(&(c + 1)) {
					result += (c + 1) * x;
				}
				x += n.parse::<i64>().unwrap();
				c += 2;
			}
			l => return Err(format!("Unknown command {:?}", l)),
		}
		if keys.contains(&c) {
			result += c * x;
		}
	}
	Ok(result.to_string())
}

#[wasm_bindgen(js_name = day10_part_two)]
pub fn part_two(input: &str) -> Result<String, String> {
	let mut x = 1;
	let mut c = 1;
	let mut result = vec!["#"];
	for mut l in input.lines().map(|l| l.split_whitespace()) {
		match (l.next(), l.next()) {
			(Some("noop"), _) => c += 1,
			(Some("addx"), Some(n)) => {
				c += 1;
				println!("{}: {}", c, x);
				if c % 40 <= x + 2 && x <= c % 40 {
					result.push("#");
				} else {
					result.push(".");
				}
				if c % 40 == 0 {
					result.push("\n")
				}
				x += n.parse::<i64>().unwrap();
				c += 1;
			}
			l => return Err(format!("Unknown command {:?}", l)),
		}
		println!("{}: {}", c, x);
		if c % 40 <= x + 2 && x <= c % 40 {
			result.push("#");
		} else {
			result.push(".");
		}
		if c % 40 == 0 {
			result.push("\n")
		}
	}
	Ok(result.join(""))
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn test() {
		let input = crate::common::get_input(10);
		assert_eq!(part_one(&input), Ok("17940".into()));
		// ZCBAJFJZ
		assert_eq!(part_two(&input), Ok("####..##..###...##....##.####...##.####.\n...#.#..#.#..#.#..#....#.#.......#....#.\n..#..#....###..#..#....#.###.....#...#..\n.#...#....#..#.####....#.#.......#..#...\n#....#..#.#..#.#..#.#..#.#....#..#.#....\n####..##..###..#..#..##..#.....##..####.\n.".into()));
	}

	#[test]
	fn test_sample() {
		let input = crate::common::get_sample_input(10);
		assert_eq!(part_one(&input), Ok("13140".into()));
		assert_eq!(part_two(&input), Ok("##..##..##..##..##..##..##..##..##..##..\n###...###...###...###...###...###...###.\n####....####....####....####....####....\n#####.....#####.....#####.....#####.....\n######......######......######......###.\n#######.......#######.......#######.....\n.".into()));
	}
}
