/*
 * License: GPL-2.0-only
 * Copyright (C) 2026, rynosdev
 * dock.rs
 * Dock
 */

use core::sync::atomic::{AtomicU32, Ordering};

use crate::apps;
use crate::video::{framebuffer, windows};

const TILE: u32 = 40;
const GAP: u32 = 10;
const MARGIN: u32 = 12;
const LIFT: u32 = 4;
const SHADE: u32 = 3;

static HOVER: AtomicU32 = AtomicU32::new(0);

fn totalw() -> u32 {
    apps::COUNT as u32 * TILE + (apps::COUNT as u32 - 1) * GAP
}

fn basex() -> u32 {
    (framebuffer::width() - totalw()) / 2
}

fn tiley() -> u32 {
    framebuffer::height() - MARGIN - TILE
}

fn tilex(index: usize) -> u32 {
    basex() + index as u32 * (TILE + GAP)
}

pub fn top() -> u32 {
    tiley().saturating_sub(LIFT + 8)
}

fn tile(index: usize, hover: bool) {
    let x = tilex(index);
    let y = if hover { tiley() - LIFT } else { tiley() };

    framebuffer::rect(x + 2, y + SHADE, TILE, TILE, 0x05080F);
    (apps::PROGRAMS[index].icon)(x, y);
}

fn mark(index: usize) {
    let x = tilex(index) + TILE / 2 - 2;
    let y = tiley() + TILE + 4;

    framebuffer::rect(x, y, 4, 4, 0x3B7BE0);
}

pub fn paint() {
    let hover = HOVER.load(Ordering::Acquire);

    crate::deskregion(basex() - 2, top(), totalw() + 6, framebuffer::height() - top());

    for i in 0..apps::COUNT {
        tile(i, hover == i as u32 + 1);

        if windows::isopen(i) {
            mark(i);
        }
    }
}

fn tileat(x: i32, y: i32) -> Option<usize> {
    let left = basex() as i32;
    let top = (tiley() - LIFT) as i32;

    if y < top || y >= (tiley() + TILE) as i32 || x < left {
        return None;
    }

    let index = (x - left) / (TILE + GAP) as i32;

    if index as usize >= apps::COUNT || (x - left) % (TILE + GAP) as i32 >= TILE as i32 {
        return None;
    }

    Some(index as usize)
}

pub fn click(x: i32, y: i32) -> Option<usize> {
    tileat(x, y)
}

pub fn hover(x: i32, y: i32) {
    let next = tileat(x, y).map(|i| i as u32 + 1).unwrap_or(0);

    if HOVER.swap(next, Ordering::AcqRel) != next {
        paint();
        framebuffer::flushrect(
            basex() - 2,
            top(),
            totalw() + 6,
            framebuffer::height() - top(),
        );
    }
}
