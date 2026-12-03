/*
 * License: GPL-2.0-only
 * Copyright (C) 2026, rynosdev
 * calc.rs
 * Calculator
 */

use core::sync::atomic::{AtomicBool, AtomicI64, AtomicU8, Ordering};

use crate::video::{font, framebuffer, ui::theme};

use super::{tile, Program};

pub const PROGRAM: Program = Program {
    name: "Calculator",
    w: 168,
    h: 212,
    icon: icon,
    paint: paint,
    click: click,
};

const PAD: u32 = 6;
const GAP: u32 = 4;
const CELL: u32 = 36;
const ROW: u32 = 30;
const DISP: u32 = 30;

const GRIDY: u32 = PAD + DISP + GAP;
const DXW: u32 = CELL * 4 + GAP * 3;

fn icon(x: u32, y: u32) {
    tile(x, y, theme::CORAL, theme::CORAL_LIGHT, theme::CORAL_DARK);
    framebuffer::rect(x + 9, y + 11, 18, 5, theme::CORAL_DARK);
    framebuffer::rect(x + 10, y + 11, 16, 4, theme::WHITE);
    framebuffer::rect(x + 9, y + 22, 18, 5, theme::CORAL_DARK);
    framebuffer::rect(x + 10, y + 22, 16, 4, theme::WHITE);
}

const KEYS: [[u8; 3]; 4] = [
    [b'C', b'/', b'x'],
    [b'7', b'8', b'9'],
    [b'4', b'5', b'6'],
    [b'1', b'2', b'3'],
];

static ACC: AtomicI64 = AtomicI64::new(0);
static CUR: AtomicI64 = AtomicI64::new(0);
static OP: AtomicU8 = AtomicU8::new(0);
static ENTER: AtomicBool = AtomicBool::new(false);

fn key(row: usize, col: usize) -> u8 {
    if row == 4 && col < 3 {
        return b'0';
    }

    if col == 3 {
        return match row {
            0 => b'-',
            1 => b'+',
            _ => b'=',
        };
    }

    KEYS[row][col]
}

fn apply(a: i64, b: i64, op: u8) -> i64 {
    match op {
        b'+' => a + b,
        b'-' => a - b,
        b'x' => a * b,
        _ => {
            if b == 0 {
                0
            } else {
                a / b
            }
        }
    }
}

fn press(label: u8) {
    if label.is_ascii_digit() {
        let digit = (label - b'0') as i64;
        let cur = if ENTER.load(Ordering::Acquire) {
            CUR.load(Ordering::Acquire)
        } else {
            0
        };

        CUR.store(cur * 10 + digit, Ordering::Release);
        ENTER.store(true, Ordering::Release);
        return;
    }

    let op = OP.load(Ordering::Acquire);

    match label {
        b'C' => {
            ACC.store(0, Ordering::Release);
            CUR.store(0, Ordering::Release);
            OP.store(0, Ordering::Release);
            ENTER.store(false, Ordering::Release);
        }
        b'=' => {
            if op != 0 {
                let value = apply(ACC.load(Ordering::Acquire), CUR.load(Ordering::Acquire), op);

                ACC.store(value, Ordering::Release);
                CUR.store(value, Ordering::Release);
                OP.store(0, Ordering::Release);
                ENTER.store(false, Ordering::Release);
            }
        }
        _ => {
            let cur = CUR.load(Ordering::Acquire);
            let value = if op != 0 {
                apply(ACC.load(Ordering::Acquire), cur, op)
            } else {
                cur
            };

            ACC.store(value, Ordering::Release);
            OP.store(label, Ordering::Release);
            ENTER.store(false, Ordering::Release);
        }
    }
}

fn number(x: u32, y: u32, value: i64) {
    let mut buf = [0u8; 20];
    let mut pos = buf.len();
    let mut left = value.unsigned_abs();

    loop {
        pos -= 1;
        buf[pos] = b'0' + (left % 10) as u8;
        left /= 10;

        if left == 0 {
            break;
        }
    }

    if value < 0 {
        pos -= 1;
        buf[pos] = b'-';
    }

    let s = unsafe { core::str::from_utf8_unchecked(&buf[pos..]) };

    font::text(x - font::textw(s), y, s, theme::TEXT);
}

fn button(x: u32, y: u32, w: u32, h: u32, label: u8) {
    let op = matches!(label, b'+' | b'-' | b'x' | b'/' | b'=');
    let (bg, fg) = if op {
        (theme::ACCENT, theme::WHITE)
    } else if label == b'C' {
        (theme::KEY_CLEAR, theme::TEXT)
    } else {
        (theme::KEY, theme::TEXT)
    };

    framebuffer::rect(x, y, w, h, bg);

    let cx = x + (w - font::width()) / 2;
    let cy = y + (h - font::height()) / 2;

    font::draw(cx, cy, label, fg);
}

fn cell(col: usize, row: usize) -> (u32, u32, u32, u32) {
    let left = col as u32 * (CELL + GAP);
    let top = row as u32 * (ROW + GAP);

    if row == 4 {
        return (left, top, CELL * 3 + GAP * 2, ROW);
    }

    if col == 3 && row == 2 {
        return (left, top, CELL, ROW * 3 + GAP * 2);
    }

    (left, top, CELL, ROW)
}

pub fn paint(x: u32, y: u32, _: u32, _: u32) {
    let dx = x + PAD;
    let dy = y + PAD;

    framebuffer::rect(dx, dy, DXW, DISP, theme::WHITE);

    let op = OP.load(Ordering::Acquire);
    let value = if ENTER.load(Ordering::Acquire) {
        CUR.load(Ordering::Acquire)
    } else if op != 0 {
        ACC.load(Ordering::Acquire)
    } else {
        CUR.load(Ordering::Acquire)
    };

    number(dx + DXW - PAD, dy + (DISP - font::height()) / 2, value);

    for row in 0..5 {
        for col in 0..4 {
            if row == 4 && col != 0 {
                continue;
            }

            if col == 3 && row > 2 {
                continue;
            }

            let (cx, cy, cw, ch) = cell(col, row);

            button(dx + cx, y + GRIDY + cy, cw, ch, key(row, col));
        }
    }
}

pub fn click(x: i32, y: i32) -> bool {
    let gx = x - PAD as i32;
    let gy = y - GRIDY as i32;

    if gx < 0 || gy < 0 {
        return false;
    }

    let col = gx / (CELL + GAP) as i32;
    let row = gy / (ROW + GAP) as i32;

    if col > 3 || row > 4 {
        return false;
    }

    if gx % (CELL + GAP) as i32 >= CELL as i32 || gy % (ROW + GAP) as i32 >= ROW as i32 {
        return false;
    }

    press(key(row as usize, col as usize));
    true
}
