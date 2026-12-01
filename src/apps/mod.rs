/*
 * License: GPL-2.0-only
 * Copyright (C) 2026, rynosdev
 * mod.rs
 * Programs
 */

pub mod calc;
pub mod hello;

pub struct Program {
    pub name: &'static str,
    pub w: u32,
    pub h: u32,
    pub icon: fn(u32, u32),
    pub paint: fn(u32, u32, u32, u32),
    pub click: fn(i32, i32) -> bool,
}

pub const PROGRAMS: &[Program] = &[hello::PROGRAM, calc::PROGRAM];
pub const COUNT: usize = PROGRAMS.len();
