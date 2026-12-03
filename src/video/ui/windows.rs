/*
 * License: GPL-2.0-only
 * Copyright (C) 2026, rynosdev
 * windows.rs
 * Windows
 */

use core::sync::atomic::{AtomicBool, AtomicI32, AtomicUsize, Ordering};

use crate::apps::{PROGRAMS, COUNT};
use crate::video::{font, framebuffer};

use super::{bar, dock, theme};

const TITLE: u32 = 22;
const CLOSE: u32 = 14;

const CROSS: [[u8; 7]; 7] = [
    *b"1000001",
    *b"0100010",
    *b"0010100",
    *b"0001000",
    *b"0010100",
    *b"0100010",
    *b"1000001",
];

static OPEN: [AtomicBool; COUNT] = [const { AtomicBool::new(false) }; COUNT];
static X: [AtomicI32; COUNT] = [const { AtomicI32::new(0) }; COUNT];
static Y: [AtomicI32; COUNT] = [const { AtomicI32::new(0) }; COUNT];
static Z: [AtomicUsize; COUNT] = [const { AtomicUsize::new(0) }; COUNT];
static ZN: AtomicUsize = AtomicUsize::new(0);
static DRAG: AtomicUsize = AtomicUsize::new(COUNT);
static GRABX: AtomicI32 = AtomicI32::new(0);
static GRABY: AtomicI32 = AtomicI32::new(0);
static DIRTY: AtomicBool = AtomicBool::new(false);

fn place(app: usize) {
    let program = &PROGRAMS[app];
    let maxx = framebuffer::width().saturating_sub(program.w);
    let maxy = dock::top().saturating_sub(program.h + TITLE);
    let x = ((maxx / 2 + app as u32 * 40).min(maxx)) as i32;
    let y = ((bar::BAR + 24 + app as u32 * 24).min(maxy)) as i32;

    X[app].store(x, Ordering::Release);
    Y[app].store(y, Ordering::Release);
}

fn find(app: usize) -> Option<usize> {
    let n = ZN.load(Ordering::Acquire);

    for i in 0..n {
        if Z[i].load(Ordering::Acquire) == app {
            return Some(i);
        }
    }

    None
}

fn push(app: usize) {
    let n = ZN.load(Ordering::Acquire);

    Z[n].store(app, Ordering::Release);
    ZN.store(n + 1, Ordering::Release);
}

fn top(app: usize) {
    let Some(at) = find(app) else {
        return;
    };

    let n = ZN.load(Ordering::Acquire);

    for i in at..n - 1 {
        Z[i].store(Z[i + 1].load(Ordering::Acquire), Ordering::Release);
    }

    Z[n - 1].store(app, Ordering::Release);
}

fn untop(app: usize) {
    let Some(at) = find(app) else {
        return;
    };

    let n = ZN.load(Ordering::Acquire);

    for i in at..n - 1 {
        Z[i].store(Z[i + 1].load(Ordering::Acquire), Ordering::Release);
    }

    ZN.store(n - 1, Ordering::Release);
}

pub fn open(app: usize) {
    if OPEN[app].load(Ordering::Acquire) {
        top(app);
    } else {
        place(app);
        OPEN[app].store(true, Ordering::Release);
        push(app);
    }

    DIRTY.store(true, Ordering::Release);
}

fn close(app: usize) {
    OPEN[app].store(false, Ordering::Release);
    untop(app);
    DIRTY.store(true, Ordering::Release);
}

fn cross(x: u32, y: u32) {
    for row in 0..7 {
        for col in 0..7 {
            if CROSS[row][col] == b'1' {
                framebuffer::pixel(x + col as u32, y + row as u32, theme::WHITE);
            }
        }
    }
}

fn button(x: u32, y: u32) {
    let cx = x + 7;
    let cy = y + 4;

    framebuffer::rect(cx, cy, CLOSE, CLOSE, theme::CLOSE);
    cross(cx + 3, cy + 3);
}

fn draw(app: usize, active: bool) {
    let program = &PROGRAMS[app];
    let x = X[app].load(Ordering::Acquire) as u32;
    let y = Y[app].load(Ordering::Acquire) as u32;
    let w = program.w;
    let h = program.h + TITLE;
    let bar = if active {
        theme::WINBAR
    } else {
        theme::WINBAR_OFF
    };

    framebuffer::rect(x, y, w, h, theme::WINDOW);
    framebuffer::rect(x, y, w, TITLE, bar);
    button(x, y);
    font::text(x + 30, y + (TITLE - font::height()) / 2, program.name, theme::INK);
    (program.paint)(x, y + TITLE, w, program.h);
}

pub fn paint() {
    let n = ZN.load(Ordering::Acquire);

    for i in 0..n {
        draw(Z[i].load(Ordering::Acquire), i + 1 == n);
    }
}

pub fn isopen(app: usize) -> bool {
    OPEN[app].load(Ordering::Acquire)
}

pub fn click(x: i32, y: i32) -> bool {
    let n = ZN.load(Ordering::Acquire);
    let mut hit = None;

    for i in (0..n).rev() {
        let app = Z[i].load(Ordering::Acquire);
        let program = &PROGRAMS[app];
        let left = X[app].load(Ordering::Acquire);
        let top = Y[app].load(Ordering::Acquire);

        if x >= left
            && y >= top
            && x < left + program.w as i32
            && y < top + (program.h + TITLE) as i32
        {
            hit = Some(app);
            break;
        }
    }

    let Some(app) = hit else {
        return false;
    };

    let lx = x - X[app].load(Ordering::Acquire);
    let ly = y - Y[app].load(Ordering::Acquire);

    top(app);
    DIRTY.store(true, Ordering::Release);

    if ly < TITLE as i32 {
        if lx >= 7 && lx < 21 && ly >= 4 && ly < 18 {
            close(app);
        } else {
            DRAG.store(app, Ordering::Release);
            GRABX.store(lx, Ordering::Release);
            GRABY.store(ly, Ordering::Release);
        }

        return true;
    }

    if (PROGRAMS[app].click)(lx, ly - TITLE as i32) {
        DIRTY.store(true, Ordering::Release);
    }

    true
}

pub fn drag(x: i32, y: i32) {
    let app = DRAG.load(Ordering::Acquire);

    if app == COUNT {
        return;
    }

    let program = &PROGRAMS[app];
    let maxx = framebuffer::width().saturating_sub(program.w) as i32;
    let maxy = dock::top().saturating_sub(program.h + TITLE) as i32;
    let nx = (x - GRABX.load(Ordering::Acquire)).clamp(0, maxx);
    let ny = (y - GRABY.load(Ordering::Acquire)).clamp(bar::BAR as i32, maxy);

    if nx != X[app].load(Ordering::Acquire) || ny != Y[app].load(Ordering::Acquire) {
        X[app].store(nx, Ordering::Release);
        Y[app].store(ny, Ordering::Release);
        DIRTY.store(true, Ordering::Release);
    }
}

pub fn dragging() -> bool {
    DRAG.load(Ordering::Acquire) != COUNT
}

pub fn release() {
    DRAG.store(COUNT, Ordering::Release);
}

pub fn dirty() -> bool {
    DIRTY.swap(false, Ordering::AcqRel)
}
