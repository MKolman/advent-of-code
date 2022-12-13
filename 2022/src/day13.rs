use std::{fmt::Display, str::FromStr};

use wasm_bindgen::prelude::*;

#[derive(Debug, PartialEq, Eq, Clone)]
enum Packet {
	Number(i64),
	Packet(Vec<Packet>),
}
impl Packet {
	fn parse(mut s: &str) -> Result<(Self, &str), String> {
		let c = s.chars().next().ok_or("This is an empty string")?;
		s = s.get(1..).unwrap();
		if c == '[' {
			let mut result = Vec::new();
			let p = s.chars().next().ok_or("This is an empty string")?;
			if p == ']' {
				return Ok((Packet::Packet(result), s.get(1..).unwrap()));
			}
			loop {
				let (p, tmp) = Self::parse(s)?;
				s = tmp;
				result.push(p);
				let c = s.chars().next().ok_or("Expected ']' or ',' found EOL")?;
				s = s.get(1..).unwrap();
				if c == ']' {
					break;
				}
				assert_eq!(c, ',')
			}
			return Ok((Packet::Packet(result), s));
		} else if ('0'..='9').contains(&c) {
			let mut n = c as i64 - '0' as i64;
			while let Some(c) = s.chars().next() {
				if !('0'..='9').contains(&c) {
					break;
				}
				n *= 10;
				n += c as i64 - '0' as i64;
				s = s.get(1..).unwrap();
			}
			return Ok((Packet::Number(n), s));
		}
		Err("Could not parse".into())
	}
}

impl Display for Packet {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Packet::Number(n) => {
				write!(f, "{}", n)?;
			}
			Packet::Packet(packs) => {
				write!(f, "[")?;
				for (i, p) in packs.iter().enumerate() {
					if i != 0 {
						write!(f, ",")?;
					}
					write!(f, "{}", p)?;
				}
				write!(f, "]")?;
			}
		}
		Ok(())
	}
}

impl FromStr for Packet {
	type Err = String;
	fn from_str(s: &str) -> Result<Self, Self::Err> {
		let (pack, s) = Self::parse(s)?;
		if s.chars().count() != 0 {
			return Err(format!("Unparsed string left in the line: {}", s));
		}
		Ok(pack)
	}
}

impl PartialOrd for Packet {
	fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
		match (self, other) {
			(Packet::Number(n), Packet::Number(m)) => n.partial_cmp(m),
			(Packet::Number(n), p) => Packet::Packet(vec![Packet::Number(*n)]).partial_cmp(p),
			(p, Packet::Number(n)) => p.partial_cmp(&Packet::Packet(vec![Packet::Number(*n)])),
			(Packet::Packet(me), Packet::Packet(ot)) => {
				let mut result = me.len().partial_cmp(&ot.len());
				for (n1, n2) in me.iter().zip(ot) {
					if n1.partial_cmp(n2) != Some(std::cmp::Ordering::Equal) {
						result = n1.partial_cmp(n2);
						break;
					}
				}
				result
			}
		}
	}
}
impl Ord for Packet {
	fn cmp(&self, other: &Self) -> std::cmp::Ordering {
		self.partial_cmp(other).unwrap()
	}
}

fn parse_input(input: &str) -> Result<Vec<(Packet, Packet)>, String> {
	let mut result = Vec::new();
	let mut lines = input.lines();
	while let Some(l1) = lines.next() {
		let l2 = lines.next().unwrap();
		lines.next();
		result.push((l1.parse()?, l2.parse()?));
	}
	Ok(result)
}

#[wasm_bindgen(js_name = day13_part_one)]
pub fn part_one(input: &str) -> Result<String, String> {
	let packs = parse_input(input)?;
	let mut result = 0;
	for (i, (a, b)) in packs.iter().enumerate() {
		if a < b {
			result += i + 1;
		}
	}
	Ok(result.to_string())
}

#[wasm_bindgen(js_name = day13_part_two)]
pub fn part_two(input: &str) -> Result<String, String> {
	let mut all: Vec<Packet> = input
		.lines()
		.filter(|l| l != &"")
		.map(|l| l.parse())
		.collect::<Result<Vec<Packet>, String>>()?;
	let two: Packet = "[[2]]".parse()?;
	let six: Packet = "[[6]]".parse()?;
	all.push(two.clone());
	all.push(six.clone());
	all.sort();
	let result = (all.iter().position(|p| p.clone() == two).unwrap() + 1)
		* (all.iter().position(|p| p.clone() == six).unwrap() + 1);

	Ok(result.to_string())
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn test() {
		let input = crate::common::get_input(13);
		assert_eq!(part_one(&input), Ok("6428".into()));
		assert_eq!(part_two(&input), Ok("22464".into()));
	}

	#[test]
	fn test_sample() {
		let input = crate::common::get_sample_input(13);
		assert_eq!(part_one(&input), Ok("13".into()));
		assert_eq!(part_two(&input), Ok("140".into()));
	}
}
