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
	let mut input0 = std::fs::read_to_string(filename).context(format!("failed to read {filename} to string 1"))?;

	let mut answerp1 = 0;
	let mut answerp2 = 0;

	#[derive(Debug)]
	enum Button {
		Push(char),
		Mul(u64),
		Div(u64),
		Oct,
		Bksp,
		Rep((char, String)),
	}

	let buttons = input0
		.trim()
		.split(' ')
		.map(|button| {
			let button = button.trim_prefix('[').trim_suffix(']');
			if button == "bksp" {
				Button::Bksp
			} else if button == "oct" {
				Button::Oct
			} else if let Some((l, r)) = button.split_once("->") {
				Button::Rep((l.chars().next().unwrap(), r.into()))
			} else if let Some(mul) = button.strip_prefix('*') {
				Button::Mul(mul.parse().unwrap())
			} else if let Some(div) = button.strip_prefix('/') {
				Button::Div(div.parse().unwrap())
			} else {
				Button::Push(button.parse().unwrap())
			}
		})
		.collect_vec();

	fn press_button(display: &mut String, button: &Button) {
		match button {
			Button::Push(c) => {
				if display == "0" {
					*display = c.to_string()
				} else {
					display.push(*c);
				}
			}
			Button::Mul(mul) => *display = (display.parse::<u64>().unwrap() * *mul).to_string(),
			Button::Div(div) => *display = (display.parse::<u64>().unwrap().saturating_div(*div)).to_string(),
			Button::Oct => *display = format!("{:o}", display.parse::<u64>().unwrap()),
			Button::Bksp => {
				let _ = display.pop();
				if display.is_empty() {
					display.push('0');
				}
			}
			Button::Rep((l, r)) => {
				*display = display.replace(*l, &r);
				// check for 000's... which probably isn't possible
				if display.parse::<u64>().unwrap() == 0 {
					*display = "0".to_string();
				}
			}
		}
	}

	let mut p1unique = HashSet::new();
	let total_buttons = buttons.len();
	println!("{buttons:?}");
	for start_button in &buttons {
		let Button::Push(start) = start_button else {
			continue;
		};
		let _ = p1unique.insert(start.to_digit(10).unwrap() as u64);
		for a in 0..total_buttons {
			let mut display = start.to_string();
			press_button(&mut display, &buttons[a]);
			let _ = p1unique.insert(display.parse().unwrap());
			for b in 0..total_buttons {
				let mut display = display.clone();
				press_button(&mut display, &buttons[b]);
				let _ = p1unique.insert(display.parse().unwrap());
			}
		}
	}

	answerp1 = p1unique.iter().sum();
	//let things = p1unique.iter().sorted().collect_vec();
	//println!("{things:#?}");

	/*
	let mut display = "0".into();
	press_button(&mut display, &Button::Push('9'));
	press_button(&mut display, &Button::Oct);
	press_button(&mut display, &Button::Oct);
	println!("{display}");
	*/

	println!("\n\n====== {filename}:\n{answerp1}\n{answerp2}\n");

	Ok(())
}
