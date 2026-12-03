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
	let mut grid: Vec<Vec<u8>> = std::fs::read_to_string(filename)
		.context("failed to read input_file to string 2")?
		.trim()
		.split('\n')
		.map(|s| s.as_bytes().to_vec())
		// .map(str::to_string)
		.collect();

	let w = grid[0].len();
	let h = grid.len();

	let mut answerp1 = 0;

	for cury in 0..h {
		for curx in 0..w {
			let current = grid[cury][curx];
			if current != b'#' {
				continue;
			}
			for nextx in curx + 1..w {
				let nextxcurrent = grid[cury][nextx];
				if nextxcurrent != b'#' {
					continue;
				}
				let dist = nextx - curx;

				let nexty = cury + dist;
				if nexty >= h {
					continue;
				}
				if grid[nexty][curx] == b'#' && grid[nexty][nextx] == b'#' {
					answerp1 += 1;
				}
			}
		}
	}

	let mut answerp2 = 0;

	println!("\n\n====== {filename}:\n{answerp1}\n{answerp2}\n");

	Ok(())
}
