use wasm_bindgen::prelude::*;
type Stack = Vec<char>;
type Rule = (usize, usize, usize);
fn parse_input(input: &str) -> Result<(Vec<Stack>, Vec<Rule>), String> {
	let mut cargo = 0;
	let mut stack = Vec::new();
	let mut rules = Vec::new();
	for l in input.lines() {
		cargo = match cargo {
			0 if !l.contains('[') => cargo + 1,
			0 => {
				let mut c = l.chars();
				let mut i = 0;
				while let Some(_) = c.next() {
					if stack.len() <= i {
						stack.push(Vec::new());
					}
					match c.next() {
						Some(k) if k != ' ' => stack[i].push(k),
						None => return Err("Initial stack format is not OK".into()),
						_ => {}
					}
					i += 1;
					c.next();
					c.next();
				}
				cargo
			}
			1 => cargo + 1,
			_ => {
				let c: Vec<_> = l.split_whitespace().collect();
				rules.push((
					c[1].parse().map_err(|_| "Can't parse number".to_string())?,
					c[3].parse().map_err(|_| "Can't parse number".to_string())?,
					c[5].parse().map_err(|_| "Can't parse number".to_string())?,
				));
				cargo
			}
		};
	}
	for s in stack.iter_mut() {
		s.reverse()
	}
	return Ok((stack, rules));
}

#[wasm_bindgen(js_name = day05_part_one)]
pub fn part_one(input: &str) -> Result<String, String> {
	let (mut stack, rules) = parse_input(input)?;
	for (n, from, to) in rules {
		for _ in 0..n {
			match stack[from - 1].pop() {
				Some(c) => stack[to - 1].push(c),
				_ => {
					return Err(format!(
						"Tried to move a crate from stack {} but there were none left.",
						from
					))
				}
			}
		}
	}
	Ok(stack
		.iter()
		.fold(String::new(), |r, s| format!("{}{}", r, s.last().unwrap())))
}

#[wasm_bindgen(js_name = day05_part_two)]
pub fn part_two(input: &str) -> Result<String, String> {
	let (mut stack, rules) = parse_input(input)?;
	for (n, from, to) in rules {
		let mut tmp = Vec::new();
		for _ in 0..n {
			match stack[from - 1].pop() {
				Some(c) => tmp.push(c),
				_ => {
					return Err(format!(
						"Tried to move a crate from stack {} but there were none left.",
						from
					))
				}
			}
		}
		for _ in 0..n {
			let c = tmp.pop().unwrap();
			stack[to - 1].push(c);
		}
	}
	Ok(stack
		.iter()
		.fold(String::new(), |r, s| format!("{}{}", r, s.last().unwrap())))
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn test() {
		let input = crate::common::get_input(5);
		assert_eq!(part_one(&input), Ok("CNSZFDVLJ".into()));
		assert_eq!(part_two(&input), Ok("QNDWLMGNS".into()));
	}

	#[test]
	fn test_sample() {
		let input = crate::common::get_sample_input(5);
		assert_eq!(part_one(&input), Ok("CMZ".into()));
		assert_eq!(part_two(&input), Ok("MCD".into()));
	}
}
