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
	let input0 = std::fs::read_to_string(filename).context(format!("failed to read {filename} to string 1"))?;
	let input0 = input0.trim();

	let mut answerp1 = 0;
	let mut answerp2 = 0;

	fn calc_dist(input: &str) -> usize {
		let pattern = "roygbvroygbv";
		let mut start = 0;
		let mut dist = 0;
		for c in input.chars() {
			if start >= pattern.len() / 2 {
				start -= pattern.len() / 2;
			}
			let p = (&pattern[start + 1..]).find(c).unwrap();
			//println!("p={p} start={start}");
			dist += p + 1;
			start = p + start + 1;
		}
		dist
	}

	answerp1 = calc_dist(&input0);

	let mut p2input = String::new();
	for c in "rvbgyo".chars() {
		for _ in 0..input0.chars().filter(|v| *v == c).count() {
			p2input.push(c);
		}
	}

	answerp2 = calc_dist(&p2input);

	println!("\n\n====== {filename}:\n{answerp1}\n{answerp2}\n");

	Ok(())
}
