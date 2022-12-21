use std::collections::HashMap;
use wasm_bindgen::prelude::*;

type Vals<'a> = HashMap<&'a str, i64>;
type Deps<'a> = HashMap<&'a str, Vec<&'a str>>;
type Expr<'a> = HashMap<&'a str, (&'a str, &'a str, &'a str)>;

fn parse(input: &str) -> Result<(Vals, Expr, Deps), String> {
	let mut vals = Vals::new();
	let mut expr = Expr::new();
	let mut deps = Deps::new();
	for l in input.lines() {
		let mut s = l.split(": ");
		let name = s.next().unwrap();
		match s.next().unwrap() {
			val if val.parse::<i64>().is_ok() => {
				vals.insert(name, val.parse::<i64>().unwrap());
			}
			exp => {
				let s: Vec<_> = exp.split_whitespace().collect();
				let (n1, op, n2) = (s[0], s[1], s[2]);
				expr.insert(name, (n1, op, n2));
				deps.entry(n1).or_default().push(name);
				deps.entry(n2).or_default().push(name);
			}
		}
	}
	Ok((vals, expr, deps))
}

// Calculate what all the monkeys say if you can.
fn fill_values<'a>(vals: &mut Vals<'a>, expr: &Expr<'a>, deps: &Deps<'a>) -> Result<(), String> {
	let mut stack: Vec<&str> = vals.keys().copied().collect();
	while let Some(name) = stack.pop() {
		if !deps.contains_key(name) {
			continue;
		}
		for var in &deps[name] {
			if vals.contains_key(var) {
				continue;
			}
			if !vals.contains_key(expr[var].0) || !vals.contains_key(expr[var].2) {
				continue;
			}
			let value = match expr[var] {
				(n1, "*", n2) => vals[n1] * vals[n2],
				(n1, "+", n2) => vals[n1] + vals[n2],
				(n1, "/", n2) => vals[n1] / vals[n2],
				(n1, "-", n2) => vals[n1] - vals[n2],
				(_, op, _) => return Err(format!("Unknown operator {}", op)),
			};
			vals.insert(var, value);
			stack.push(var);
		}
	}
	Ok(())
}

#[derive(Debug)]
enum Ast {
	Val(i64),
	Ident(String),
	Op(Box<Ast>, char, Box<Ast>),
}

fn get_ast(var: &str, vals: &Vals, expr: &Expr) -> Ast {
	if vals.contains_key(var) {
		return Ast::Val(vals[var]);
	}
	match expr.get(var) {
		None => Ast::Ident(var.to_string()),
		Some((n1, op, n2)) => Ast::Op(
			Box::new(get_ast(n1, vals, expr)),
			op.chars().next().unwrap(),
			Box::new(get_ast(n2, vals, expr)),
		),
	}
}

fn solve(ast: Ast, value: i64) -> Result<i64, String> {
	match ast {
		Ast::Ident(_) => Ok(value),
		Ast::Val(v) => Err(format!("Can't equate {} and {}", v, value)),
		Ast::Op(left, op, right) => match (*left, op, *right) {
			(Ast::Val(v), '+', ast) | (ast, '+', Ast::Val(v)) => solve(ast, value - v),
			(Ast::Val(v), '*', ast) | (ast, '*', Ast::Val(v)) => solve(ast, value / v),
			(Ast::Val(v), '-', ast) => solve(ast, v - value),
			(ast, '-', Ast::Val(v)) => solve(ast, v + value),
			(Ast::Val(v), '/', ast) => solve(ast, v / value),
			(ast, '/', Ast::Val(v)) => solve(ast, v * value),
			(left, op, right) => Err(format!("Equation too hard: {:?} {} {:?}", left, op, right)),
		},
	}
}

#[wasm_bindgen(js_name = day21_part_one)]
pub fn part_one(input: &str) -> Result<String, String> {
	let (mut vals, expr, deps) = parse(input)?;
	fill_values(&mut vals, &expr, &deps)?;
	Ok(vals["root"].to_string())
}

#[wasm_bindgen(js_name = day21_part_two)]
pub fn part_two(input: &str) -> Result<String, String> {
	let (mut vals, expr, deps) = parse(input)?;

	vals.remove("humn");
	fill_values(&mut vals, &expr, &deps)?;

	let val = match (
		get_ast(expr["root"].0, &vals, &expr),
		get_ast(expr["root"].2, &vals, &expr),
	) {
		(Ast::Val(value), ast) | (ast, Ast::Val(value)) => solve(ast, value),
		_ => return Err("Can't solve such hard problems".to_string()),
	}?;

	Ok(val.to_string())
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn test() {
		let input = crate::common::get_input(21);
		assert_eq!(part_one(&input), Ok("324122188240430".into()));
		assert_eq!(part_two(&input), Ok("3412650897405".into()));
	}

	#[test]
	fn test_sample() {
		let input = crate::common::get_sample_input(21);
		assert_eq!(part_one(&input), Ok("152".into()));
		assert_eq!(part_two(&input), Ok("301".into()));
	}
}
