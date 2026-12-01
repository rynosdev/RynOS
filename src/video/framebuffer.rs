/*
 * License: GPL-2.0-only
 * Copyright (C) 2026, rynosdev
 * framebuffer.rs
 * Framebuffer
 */

use alloc::vec;
use core::ptr;
use core::sync::atomic::{AtomicPtr, AtomicU32, AtomicU64, AtomicU8, Ordering};

static ADDR: AtomicU64 = AtomicU64::new(0);
static WIDTH: AtomicU32 = AtomicU32::new(0);
static HEIGHT: AtomicU32 = AtomicU32::new(0);
static PITCH: AtomicU32 = AtomicU32::new(0);
static BPP: AtomicU8 = AtomicU8::new(0);

// draw here first, then copy to the screen
static BACK: AtomicPtr<u32> = AtomicPtr::new(ptr::null_mut());

pub fn init(addr: u64, width: u32, height: u32, pitch: u32, bpp: u8) {
    let len = width as usize * height as usize;
    let mut buf = vec![0u32; len];
    let back = buf.as_mut_ptr();

    core::mem::forget(buf);

    ADDR.store(addr, Ordering::Release);
    WIDTH.store(width, Ordering::Release);
    HEIGHT.store(height, Ordering::Release);
    PITCH.store(pitch, Ordering::Release);
    BPP.store(bpp, Ordering::Release);
    BACK.store(back, Ordering::Release);
}

pub fn width() -> u32 {
    WIDTH.load(Ordering::Acquire)
}

pub fn height() -> u32 {
    HEIGHT.load(Ordering::Acquire)
}

pub fn pixel(x: u32, y: u32, color: u32) {
    if x >= width() || y >= height() {
        return;
    }

    let back = BACK.load(Ordering::Acquire);
    let index = y as usize * width() as usize + x as usize;

    unsafe {
        back.add(index).write(color & 0x00FF_FFFF);
    }
}

pub fn get(x: u32, y: u32) -> u32 {
    if x >= width() || y >= height() {
        return 0;
    }

    let back = BACK.load(Ordering::Acquire);
    let index = y as usize * width() as usize + x as usize;

    unsafe { back.add(index).read() }
}

pub fn rect(x: u32, y: u32, w: u32, h: u32, color: u32) {
    let width = width();
    let height = height();
    let x1 = (x + w).min(width);
    let y1 = (y + h).min(height);

    if x >= x1 || y >= y1 {
        return;
    }

    let back = BACK.load(Ordering::Acquire);
    let color = color & 0x00FF_FFFF;

    for row in y..y1 {
        let start = row as usize * width as usize + x as usize;

        for col in 0..(x1 - x) as usize {
            unsafe {
                back.add(start + col).write(color);
            }
        }
    }
}

fn store(x: u32, y: u32, color: u32) {
    let addr = ADDR.load(Ordering::Acquire);
    let pitch = PITCH.load(Ordering::Acquire);
    let bpp = BPP.load(Ordering::Acquire);
    let ptr = (addr + y as u64 * pitch as u64 + x as u64 * (bpp / 8) as u64) as *mut u8;
    let r = ((color >> 16) & 0xFF) as u8;
    let g = ((color >> 8) & 0xFF) as u8;
    let b = (color & 0xFF) as u8;

    unsafe {
        match bpp {
            32 => (ptr as *mut u32).write_volatile(color | 0xFF00_0000),
            24 => {
                ptr.write_volatile(b);
                ptr.add(1).write_volatile(g);
                ptr.add(2).write_volatile(r);
            }
            16 => {
                let value = ((r as u16 >> 3) << 11) | ((g as u16 >> 2) << 5) | (b as u16 >> 3);
                (ptr as *mut u16).write_volatile(value);
            }
            _ => {}
        }
    }
}

pub fn flushrect(x: u32, y: u32, w: u32, h: u32) {
    let width = width();
    let height = height();
    let x1 = (x + w).min(width);
    let y1 = (y + h).min(height);

    if x >= x1 || y >= y1 {
        return;
    }

    let back = BACK.load(Ordering::Acquire);
    let addr = ADDR.load(Ordering::Acquire);
    let pitch = PITCH.load(Ordering::Acquire);

    if BPP.load(Ordering::Acquire) == 32 {
        for row in y..y1 {
            let src = unsafe { back.add(row as usize * width as usize + x as usize) };
            let dst = (addr + row as u64 * pitch as u64 + x as u64 * 4) as *mut u32;

            unsafe {
                ptr::copy_nonoverlapping(src, dst, (x1 - x) as usize);
            }
        }

        return;
    }

    for row in y..y1 {
        for col in x..x1 {
            let color = unsafe { back.add(row as usize * width as usize + col as usize).read() };
            store(col, row, color);
        }
    }
}

pub fn flush() {
    flushrect(0, 0, width(), height());
}
