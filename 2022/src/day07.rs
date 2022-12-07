use std::collections::HashMap;

use wasm_bindgen::prelude::*;

enum Cmd {
	CdUp,
	CdAbs(String),
	CdRel(String),
	Ls,
	File(usize, String),
	Dir(String),
}

impl std::str::FromStr for Cmd {
	type Err = String;
	fn from_str(l: &str) -> Result<Self, Self::Err> {
		let mut c = l.split_whitespace();
		match (c.next(), c.next(), c.next()) {
			(Some("$"), Some("cd"), Some("..")) => Ok(Cmd::CdUp),
			(Some("$"), Some("cd"), Some(fname)) if fname.starts_with('/') => {
				Ok(Cmd::CdAbs(fname.trim_end_matches('/').into()))
			}
			(Some("$"), Some("cd"), Some(fname)) => Ok(Cmd::CdRel(fname.into())),
			(Some("$"), Some("ls"), None) => Ok(Cmd::Ls),
			(Some("dir"), Some(fname), None) => Ok(Cmd::Dir(fname.into())),
			(Some(size), Some(fname), None) if size.parse::<usize>().is_ok() => {
				Ok(Cmd::File(size.parse().unwrap(), fname.into()))
			}
			_ => Err(format!("Unknown command {}", l)),
		}
	}
}

fn parse_input(input: &str) -> Result<Vec<Cmd>, String> {
	input.lines().map(|l| l.parse()).collect()
}

fn get_folder_sizes(cmds: Vec<Cmd>) -> HashMap<String, usize> {
	let mut sizes: HashMap<String, usize> = HashMap::new();
	let mut dir = Vec::new();
	for cmd in cmds {
		match cmd {
			Cmd::CdUp => _ = dir.pop(),
			Cmd::CdAbs(fname) => dir = vec![fname],
			Cmd::CdRel(fname) => dir.push(fname),
			Cmd::Ls => {}
			Cmd::Dir(_) => {}
			Cmd::File(size, _) => {
				for i in 0..dir.len() {
					*sizes.entry(dir[..i + 1].join("/")).or_default() += size;
				}
			}
		};
	}
	sizes
}

#[wasm_bindgen(js_name = day07_part_one)]
pub fn part_one(input: &str) -> Result<String, String> {
	let folders = get_folder_sizes(parse_input(input)?);
	Ok(folders
		.values()
		.filter(|&v| *v <= 100000)
		.sum::<usize>()
		.to_string())
}

#[wasm_bindgen(js_name = day07_part_two)]
pub fn part_two(input: &str) -> Result<String, String> {
	let folders = get_folder_sizes(parse_input(input)?);
	let s = folders.get("").ok_or("No root directory")? - 40000000;
	Ok(folders
		.values()
		.filter(|&v| *v >= s)
		.min()
		.ok_or("No files or folders")?
		.to_string())
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn test() {
		let input = crate::common::get_input(7);
		assert_eq!(part_one(&input), Ok("1648397".into()));
		assert_eq!(part_two(&input), Ok("1815525".into()));
	}

	#[test]
	fn test_sample() {
		let input = crate::common::get_sample_input(7);
		assert_eq!(part_one(&input), Ok("95437".into()));
		assert_eq!(part_two(&input), Ok("24933642".into()));
	}
}
