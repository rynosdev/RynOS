/*
 * License: GPL-2.0-only
 * Copyright (C) 2026, rynosdev
 * hello.rs
 * Hello window
 */

use crate::video::{font, framebuffer};

use super::Program;

pub const PROGRAM: Program = Program {
    name: "Hello world",
    w: 224,
    h: 74,
    icon: icon,
    paint: paint,
    click: click,
};

fn icon(x: u32, y: u32) {
    framebuffer::rect(x, y, 40, 40, 0x2F80ED);
    framebuffer::rect(x, y, 40, 2, 0x5AA0F5);
    framebuffer::rect(x, y + 37, 40, 3, 0x2568C4);
    framebuffer::rect(x + 12, y + 14, 4, 4, 0xFFFFFF);
    framebuffer::rect(x + 24, y + 14, 4, 4, 0xFFFFFF);
    framebuffer::rect(x + 11, y + 22, 3, 3, 0xFFFFFF);
    framebuffer::rect(x + 26, y + 22, 3, 3, 0xFFFFFF);
    framebuffer::rect(x + 14, y + 25, 12, 3, 0xFFFFFF);
    framebuffer::rect(x + 32, y + 5, 5, 5, 0xFFD166);
}

pub fn paint(x: u32, y: u32, w: u32, h: u32) {
    let text = "Hello world from RynOS";
    let tx = x + (w - font::textw(text)) / 2;
    let ty = y + (h - font::height()) / 2;

    font::text(tx, ty, text, 0x161616);
}

pub fn click(_: i32, _: i32) -> bool {
    false
}
