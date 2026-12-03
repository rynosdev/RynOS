/*
 * License: GPL-2.0-only
 * Copyright (C) 2026, rynosdev
 * mod.rs
 * Programs
 */

pub mod calc;
pub mod hello;
pub mod info;

pub struct Program {
    pub name: &'static str,
    pub w: u32,
    pub h: u32,
    pub icon: fn(u32, u32),
    pub paint: fn(u32, u32, u32, u32),
    pub click: fn(i32, i32) -> bool,
}

pub const PROGRAMS: &[Program] = &[hello::PROGRAM, calc::PROGRAM, info::PROGRAM];
pub const COUNT: usize = PROGRAMS.len();
pub const DOCK: &[usize] = &[0, 1];
pub const INFO: usize = 2;

pub fn tile(x: u32, y: u32, base: u32, light: u32, dark: u32) {
    crate::video::framebuffer::rect(x, y, 40, 40, base);
    crate::video::framebuffer::rect(x, y, 40, 1, light);
    crate::video::framebuffer::rect(x, y, 1, 40, light);
    crate::video::framebuffer::rect(x, y + 39, 40, 1, dark);
    crate::video::framebuffer::rect(x + 39, y, 1, 40, dark);
}
