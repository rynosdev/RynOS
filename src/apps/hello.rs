/*
 * License: GPL-2.0-only
 * Copyright (C) 2026, rynosdev
 * hello.rs
 * Hello window
 */

use crate::video::{font, framebuffer, ui::theme};

use super::{tile, Program};

pub const PROGRAM: Program = Program {
    name: "Hello world",
    w: 224,
    h: 74,
    icon: icon,
    paint: paint,
    click: click,
};

fn icon(x: u32, y: u32) {
    tile(x, y, theme::BLUE, theme::BLUE_LIGHT, theme::BLUE_DARK);
    framebuffer::rect(x + 7, y + 8, 26, 20, theme::BLUE_DARK);
    framebuffer::rect(x + 8, y + 9, 24, 18, theme::WHITE);
    framebuffer::rect(x + 11, y + 27, 6, 4, theme::WHITE);

    for col in 0..3 {
        framebuffer::rect(x + 12 + col * 6, y + 16, 3, 3, theme::BLUE);
    }
}

pub fn paint(x: u32, y: u32, w: u32, h: u32) {
    let text = "Hello world from RynOS";
    let tx = x + (w - font::textw(text)) / 2;
    let ty = y + (h - font::height()) / 2;

    font::text(tx, ty, text, theme::TEXT);
}

pub fn click(_: i32, _: i32) -> bool {
    false
}
