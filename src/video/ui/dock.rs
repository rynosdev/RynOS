/*
 * License: GPL-2.0-only
 * Copyright (C) 2026, rynosdev
 * dock.rs
 * Dock
 */

use core::sync::atomic::{AtomicU32, Ordering};

use crate::apps;
use crate::video::framebuffer as fb;

use super::{theme, windows};

const TILE: u32 = 40;
const GAP: u32 = 10;
const MARGIN: u32 = 12;
const LIFT: u32 = 6;
const EASE: [u32; 12] = [0, 1, 2, 3, 4, 4, 5, 5, 6, 6, 6, 6];

static HOVER: AtomicU32 = AtomicU32::new(0);
static LIFTV: AtomicU32 = AtomicU32::new(0);

fn totalw() -> u32 {
    apps::DOCK.len() as u32 * TILE + (apps::DOCK.len() as u32 - 1) * GAP
}

fn basex() -> u32 {
    (fb::width() - totalw()) / 2
}

fn tiley() -> u32 {
    fb::height() - MARGIN - TILE
}

fn tilex(slot: usize) -> u32 {
    basex() + slot as u32 * (TILE + GAP)
}

pub fn top() -> u32 {
    tiley() - LIFT - 2
}

fn region() -> (u32, u32, u32, u32) {
    (basex() - 2, top(), totalw() + 6, fb::height() - top())
}

fn tile(slot: usize, lift: u32, hover: bool) {
    let x = tilex(slot);
    let y = tiley() - lift;

    (apps::PROGRAMS[apps::DOCK[slot]].icon)(x, y);

    if hover {
        fb::rect(x, y, TILE, 1, theme::ACCENT);
    }
}

fn mark(slot: usize) {
    let x = tilex(slot) + TILE / 2 - 3;
    let y = tiley() + TILE + 4;

    for row in 0..6 {
        let (off, w) = match row {
            0 | 5 => (2, 2),
            1 | 4 => (1, 4),
            _ => (0, 6),
        };

        fb::rect(x + off, y + row, w, 1, theme::DOT);
    }
}

pub fn paint() {
    let (x, y, w, h) = region();
    let lift = EASE[LIFTV.load(Ordering::Acquire) as usize];
    let hover = HOVER.load(Ordering::Acquire);

    crate::deskregion(x, y, w, h);

    for i in 0..apps::DOCK.len() {
        tile(i, lift, hover == i as u32 + 1);

        if windows::isopen(apps::DOCK[i]) {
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

    if index as usize >= apps::DOCK.len() || (x - left) % (TILE + GAP) as i32 >= TILE as i32 {
        return None;
    }

    Some(index as usize)
}

pub fn click(x: i32, y: i32) -> Option<usize> {
    tileat(x, y).map(|slot| apps::DOCK[slot])
}

pub fn hover(x: i32, y: i32) {
    let next = tileat(x, y).map(|i| i as u32 + 1).unwrap_or(0);

    HOVER.store(next, Ordering::Release);
}

pub fn tick() -> bool {
    let target = if HOVER.load(Ordering::Acquire) == 0 {
        0
    } else {
        (EASE.len() - 1) as u32
    };

    let cur = LIFTV.load(Ordering::Acquire);

    let next = if cur < target {
        cur + 1
    } else if cur > target {
        cur - 1
    } else {
        return false;
    };

    LIFTV.store(next, Ordering::Release);
    true
}

pub fn flush() {
    let (x, y, w, h) = region();

    fb::flushrect(x, y, w, h);
}
