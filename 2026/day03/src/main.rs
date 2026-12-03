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
	assert_eq!(w, h);

	let mut answerp1 = 0;
	let mut answerp2 = 0;

	for cury in 0..h - 1 {
		for curx in 0..w - 1 {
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
					answerp2 += 1;
				}
			}
		}
	}

	let maxsteps = w - 1;
	for cury in 0..h - 1 {
		for curx in 1..w - 1 {
			let current = grid[cury][curx];
			//println!("!! cury={cury} curx={curx}");
			if current != b'#' {
				continue;
			}

			let maxsteps = max(h - cury, w - curx) - 1;
			//println!("maxsteps = {maxsteps}");

			for total_steps in 2..=maxsteps {
				//println!("total_steps = {total_steps}");
				for alt in 1..total_steps {
					let steps1 = alt;
					let steps2 = total_steps - steps1;
					//println!(" s1 = {steps1}");
					//println!(" s2 = {steps2}");

					let rightx = curx + steps1;
					if rightx >= w {
						//println!("  rightx >= h (curx={curx} w={w})");
						continue;
					}
					let righty = cury + steps2;
					if righty >= h {
						//println!("  righty >= h (cury={cury} h={h})");
						continue;
					}
					if grid[righty][rightx] != b'#' {
						//println!("  no right");
						continue;
					}

					let bottomy = righty + steps1;
					if bottomy >= h {
						continue;
					}
					let (bottomx, overflow) = rightx.overflowing_sub(steps2);
					if overflow {
						continue;
					}
					if grid[bottomy][bottomx] != b'#' {
						//println!("  no bottom");
						continue;
					}

					let (leftx, overflow) = bottomx.overflowing_sub(steps1);
					if overflow {
						continue;
					}
					let (lefty, overflow) = bottomy.overflowing_sub(steps2);
					if overflow {
						continue;
					}

					if grid[lefty][leftx] != b'#' {
						//println!("  no left");
						continue;
					}

					answerp2 += 1;
				}
			}
		}
	}

	println!("\n\n====== {filename}:\n{answerp1}\n{answerp2}\n");

	Ok(())
}
