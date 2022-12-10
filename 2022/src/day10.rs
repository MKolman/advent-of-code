use wasm_bindgen::prelude::*;

enum Cmd {
	Noop,
	AddX(i64),
}

fn lexer(code: &str) -> Result<Vec<Cmd>, String> {
	code.lines()
		.map(|l| l.split_whitespace())
		.map(|mut s| match (s.next(), s.next()) {
			(Some("noop"), None) => Ok(Cmd::Noop),
			(Some("addx"), Some(n)) if n.parse::<i64>().is_ok() => {
				Ok(Cmd::AddX(n.parse().unwrap()))
			}
			c => Err(format!("Unknown command {:?}", c)),
		})
		.collect()
}

fn interpreter(code: &[Cmd]) -> Vec<i64> {
	let mut x = 1;
	let mut result = Vec::new();
	for cmd in code {
		match cmd {
			Cmd::Noop => result.push(x),
			Cmd::AddX(n) => {
				result.push(x);
				result.push(x);
				x += n;
			}
		}
	}
	result
}

#[wasm_bindgen(js_name = day10_part_one)]
pub fn part_one(input: &str) -> Result<String, String> {
	let cmd = lexer(input)?;
	let xs = interpreter(&cmd);
	Ok(vec![20, 60, 100, 140, 180, 220]
		.iter()
		.map(|&i| i * xs[i as usize - 1])
		.sum::<i64>()
		.to_string())
}

#[wasm_bindgen(js_name = day10_part_two)]
pub fn part_two(input: &str) -> Result<String, String> {
	let xs = interpreter(&lexer(input)?);
	let result = xs
		.iter()
		.enumerate()
		.map(
			|(i, x)| match (i % 40 == 0, (x - 1..=x + 1).contains(&(i as i64 % 40))) {
				(true, true) => "\n#",
				(true, false) => "\n.",
				(false, true) => "#",
				(false, false) => ".",
			},
		)
		.collect::<Vec<_>>()
		.join("");
	Ok(result)
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn test() {
		let input = crate::common::get_input(10);
		assert_eq!(part_one(&input), Ok("17940".into()));
		// ZCBAJFJZ
		assert_eq!(
			part_two(&input),
			Ok("
####..##..###...##....##.####...##.####.
...#.#..#.#..#.#..#....#.#.......#....#.
..#..#....###..#..#....#.###.....#...#..
.#...#....#..#.####....#.#.......#..#...
#....#..#.#..#.#..#.#..#.#....#..#.#....
####..##..###..#..#..##..#.....##..####."
				.into())
		);
	}

	#[test]
	fn test_sample() {
		let input = crate::common::get_sample_input(10);
		assert_eq!(part_one(&input), Ok("13140".into()));
		assert_eq!(
			part_two(&input),
			Ok("
##..##..##..##..##..##..##..##..##..##..
###...###...###...###...###...###...###.
####....####....####....####....####....
#####.....#####.....#####.....#####.....
######......######......######......####
#######.......#######.......#######....."
				.into())
		);
	}
}
