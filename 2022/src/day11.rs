use std::str::Lines;

use wasm_bindgen::prelude::*;

#[derive(Debug)]
struct Monkey {
	pub items: Vec<i64>,
	pub op_: (String, String, String),
	pub test_div: i64,
	pub if_true: usize,
	pub if_false: usize,
	pub counter: i64,
}

impl Monkey {
	fn parse(lines: &mut Lines) -> Result<Monkey, String> {
		if let (Some(_name), Some(items), Some(op), Some(test), Some(iftrue), Some(iffalse)) = (
			lines.next(),
			lines.next(),
			lines.next(),
			lines.next(),
			lines.next(),
			lines.next(),
		) {
			return Ok(Monkey {
				items: items
					.strip_prefix("  Starting items: ")
					.unwrap()
					.split(", ")
					.map(|n| n.parse::<i64>().unwrap())
					.collect(),
				op_: Self::parse_op(op),
				test_div: test
					.strip_prefix("  Test: divisible by ")
					.unwrap()
					.parse()
					.unwrap(),
				if_true: iftrue
					.strip_prefix("    If true: throw to monkey ")
					.unwrap()
					.parse()
					.unwrap(),
				if_false: iffalse
					.strip_prefix("    If false: throw to monkey ")
					.unwrap()
					.parse()
					.unwrap(),
				counter: 0,
			});
		}
		Err("Invalid Monkey format".into())
	}

	fn parse_op(inp: &str) -> (String, String, String) {
		let mut tokens = inp
			.strip_prefix("  Operation: new = ")
			.unwrap()
			.split_whitespace();
		(
			tokens.next().unwrap().to_string(),
			tokens.next().unwrap().to_string(),
			tokens.next().unwrap().to_string(),
		)
	}
	fn op(&self, old: i64) -> i64 {
		let (a, op, b) = &self.op_;
		let a = if a == "old" { old } else { a.parse().unwrap() };
		let b = if b == "old" { old } else { b.parse().unwrap() };
		match op.as_str() {
			"+" => a + b,
			"-" => a - b,
			"*" => a * b,
			"/" => a / b,
			_ => panic!("wat"),
		}
	}
	fn throw(&mut self, old: i64, div: i64) -> (i64, usize) {
		let new = self.op(old) / div;
		self.counter += 1;
		if new % self.test_div == 0 {
			(new, self.if_true)
		} else {
			(new, self.if_false)
		}
	}
}

fn parse_input(input: &str) -> Result<Vec<Monkey>, String> {
	let mut result = Vec::new();
	let mut lines = input.lines();
	loop {
		result.push(Monkey::parse(&mut lines)?);
		if lines.next().is_none() {
			return Ok(result);
		}
	}
}

pub fn solve(input: &str, rep: usize, div: i64) -> Result<String, String> {
	let mut mons = parse_input(input)?;
	let modulo = mons.iter().fold(1, |a, m| a * m.test_div);
	for _ in 0..rep {
		for i in 0..mons.len() {
			for it in mons[i].items.clone() {
				let (it, j) = mons[i].throw(it, div);
				mons[j].items.push(it % modulo);
			}
			mons[i].items = Vec::new();
		}
	}
	mons.sort_by_key(|m| m.counter);
	Ok((mons.pop().unwrap().counter * mons.pop().unwrap().counter).to_string())
}

#[wasm_bindgen(js_name = day11_part_one)]
pub fn part_one(input: &str) -> Result<String, String> {
	solve(input, 20, 3)
}

#[wasm_bindgen(js_name = day11_part_two)]
pub fn part_two(input: &str) -> Result<String, String> {
	solve(input, 10000, 1)
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn test() {
		let input = crate::common::get_input(11);
		assert_eq!(part_one(&input), Ok("117624".into()));
		assert_eq!(part_two(&input), Ok("16792940265".into()));
	}

	#[test]
	fn test_sample() {
		let input = crate::common::get_sample_input(11);
		assert_eq!(part_one(&input), Ok("10605".into()));
		assert_eq!(part_two(&input), Ok("2713310158".into()));
	}
}
