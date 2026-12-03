/*
 * License: GPL-2.0-only
 * Copyright (C) 2026, rynosdev
 * bar.rs
 * Top bar
 */

use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use crate::cpu::rtc;
use crate::video::{font, framebuffer};

use super::theme;

pub const BAR: u32 = 24;

const IH: u32 = 22;
const PAD: u32 = 12;
const TITLE: &str = "RynOS";

#[derive(Clone, Copy)]
pub enum Act {
    None,
    Info,
    Shutdown,
    Reboot,
}

#[derive(Clone, Copy)]
struct Item {
    text: &'static str,
    act: Act,
}

static OPEN: AtomicBool = AtomicBool::new(false);
static HOVER: AtomicU32 = AtomicU32::new(0);
static DIRTY: AtomicBool = AtomicBool::new(false);

const ITEMS: [Item; 3] = [
    Item {
        text: "Info",
        act: Act::Info,
    },
    Item {
        text: "Shutdown",
        act: Act::Shutdown,
    },
    Item {
        text: "Reboot",
        act: Act::Reboot,
    },
];

fn boxx() -> u32 {
    5
}

fn boxy() -> u32 {
    BAR
}

fn boxw() -> u32 {
    let mut w = 0;

    for item in ITEMS {
        w = w.max(font::textw(item.text));
    }

    w + PAD * 2 + 8
}

fn boxh() -> u32 {
    ITEMS.len() as u32 * IH + 8
}

fn bar() {
    framebuffer::rect(0, 0, framebuffer::width(), BAR, theme::TOP);
    framebuffer::rect(0, BAR - 1, framebuffer::width(), 1, theme::TOP_LINE);
}

fn title() {
    let w = font::textw(TITLE) + 10;

    if OPEN.load(Ordering::Acquire) {
        framebuffer::rect(5, 0, w, BAR, theme::ACCENT);
        font::text(10, 4, TITLE, theme::WHITE);
    } else {
        font::text(10, 4, TITLE, theme::INK);
    }
}

fn clock(t: rtc::Time) {
    let mut buf = [0u8; 9];
    let day = rtc::name(t.day).as_bytes();

    buf[0] = day[0];
    buf[1] = day[1];
    buf[2] = day[2];
    buf[3] = b' ';

    let mut i = 4;

    if t.hour >= 10 {
        buf[i] = b'0' + t.hour / 10;
        i += 1;
    }

    buf[i] = b'0' + t.hour % 10;
    i += 1;
    buf[i] = b':';
    i += 1;
    buf[i] = b'0' + t.min / 10;
    i += 1;
    buf[i] = b'0' + t.min % 10;
    i += 1;

    let s = unsafe { core::str::from_utf8_unchecked(&buf[..i]) };
    let x = framebuffer::width() - 10 - font::textw(s);

    font::text(x, 4, s, theme::INK);
}

fn dropdown() {
    let x = boxx();
    let y = boxy();
    let w = boxw();
    let hover = HOVER.load(Ordering::Acquire);

    framebuffer::rect(x, y, w, boxh(), theme::MENU);

    for (i, item) in ITEMS.iter().enumerate() {
        let iy = y + 4 + i as u32 * IH;
        let ty = iy + (IH - font::height()) / 2;

        if hover == i as u32 + 1 {
            framebuffer::rect(x, iy, w, IH, theme::ACCENT);
            font::text(x + PAD, ty, item.text, theme::WHITE);
        } else {
            font::text(x + PAD, ty, item.text, theme::INK);
        }
    }
}

pub fn paint(time: rtc::Time) {
    bar();
    title();
    clock(time);

    if OPEN.load(Ordering::Acquire) {
        dropdown();
    }
}

pub fn isopen() -> bool {
    OPEN.load(Ordering::Acquire)
}

fn toggle(open: bool) {
    OPEN.store(open, Ordering::Release);
    HOVER.store(0, Ordering::Release);
    DIRTY.store(true, Ordering::Release);
}

fn itemat(x: i32, y: i32) -> Option<usize> {
    let left = boxx() as i32;
    let top = (boxy() + 4) as i32;
    let w = boxw() as i32;
    let h = (ITEMS.len() as u32 * IH) as i32;

    if x < left || x >= left + w || y < top || y >= top + h {
        return None;
    }

    Some(((y - top) / IH as i32) as usize)
}

pub fn click(x: i32, y: i32) -> Act {
    if y >= 0 && y < BAR as i32 {
        let title = font::textw(TITLE) as i32;

        if x >= 5 && x < 5 + title + 10 {
            toggle(!OPEN.load(Ordering::Acquire));
        } else if OPEN.load(Ordering::Acquire) {
            toggle(false);
        }

        return Act::None;
    }

    if OPEN.load(Ordering::Acquire) {
        if let Some(index) = itemat(x, y) {
            toggle(false);
            return ITEMS[index].act;
        }

        toggle(false);
    }

    Act::None
}

pub fn hover(x: i32, y: i32) {
    if !OPEN.load(Ordering::Acquire) {
        return;
    }

    let next = itemat(x, y).map(|i| i as u32 + 1).unwrap_or(0);

    if HOVER.swap(next, Ordering::AcqRel) != next {
        dropdown();
        framebuffer::flushrect(boxx(), boxy(), boxw(), boxh());
    }
}

pub fn dirty() -> bool {
    DIRTY.swap(false, Ordering::AcqRel)
}
