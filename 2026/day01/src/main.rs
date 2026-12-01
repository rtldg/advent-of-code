#![allow(dead_code)]
#![allow(unused_variables)]
#![allow(unused_mut)]
#![allow(unused_imports)]
#![allow(non_snake_case)]

use core::cmp::Ordering;
use core::cmp::{max, min};
use std::{collections::HashMap, collections::HashSet, error::Error};

use anyhow::Context;
use itertools::Itertools;
use rayon::prelude::*;

fn main() -> anyhow::Result<()> {
	unsafe {
		std::env::set_var("RUST_BACKTRACE", "full");
	}
	swag("test_input")?;
	swag("input")?;
	Ok(())
}

fn swag(filename: &str) -> anyhow::Result<()> {
	let mut input0: Vec<String> = std::fs::read_to_string(filename)
		.context(format!("failed to read {filename} to string 2"))?
		.trim()
		.split('\n')
		.map(str::to_string)
		.collect();

	let mut answerp1 = 0;
	let mut answerp2 = 0;

	let mut counts: HashMap<u32, u32> = HashMap::new();

	for (lineno, line) in input0.iter().enumerate() {
		*counts.entry(line.parse()?).or_default() += 1;
	}

	let x = counts.iter().k_largest_by_key(3, |(k, v)| *v);
	answerp1 = x.map(|(k, v)| *k).product();

	let x = counts.iter().k_smallest_by_key(3, |(k, v)| *v);
	answerp2 = x.map(|(k, v)| *k).product();

	println!("\n\n====== {filename}:\n{answerp1}\n{answerp2}\n");

	Ok(())
}
