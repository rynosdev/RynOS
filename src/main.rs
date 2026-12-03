/*
 * License: GPL-2.0-only
 * Copyright (C) 2026, rynosdev
 * main.rs
 * Kernel init
 */

#![feature(alloc_error_handler)]
#![no_std]
#![no_main]

extern crate alloc;

mod apps;
mod cpu;
mod drivers;
mod fs;
mod io;
mod mm;
mod video;

use core::arch::asm;
use core::ptr::read_unaligned;
use core::sync::atomic::{AtomicU64, Ordering};

use cpu::{gdt, idt, interrupts, pit, power, rtc};
use drivers::ata::ata;
use drivers::ps2::mouse;
use fs::rfs::Rfs;
use video::{framebuffer, ui::{bar, dock, windows}};

const BOOT: u32 = 0x36D7_6289;
const FB: u32 = 8;
const MEM: u32 = 0;
const MEMMAP: u32 = 6;

static MEMKB: AtomicU64 = AtomicU64::new(0);

pub fn memkb() -> u64 {
    MEMKB.load(Ordering::Acquire)
}

fn u32at(ptr: *const u8, off: usize) -> u32 {
    unsafe { read_unaligned(ptr.add(off) as *const u32) }
}

fn u64at(ptr: *const u8, off: usize) -> u64 {
    unsafe { read_unaligned(ptr.add(off) as *const u64) }
}

fn video(info: u64) -> bool {
    let ptr = info as *const u8;
    let total = u32at(ptr, 0);
    let mut off = 8;

    while off + 8 <= total as usize {
        let kind = u32at(ptr, off);
        let size = u32at(ptr, off + 4) as usize;

        if size < 8 {
            break;
        }

        if kind == MEM && size >= 16 {
            let kb = u32at(ptr, off + 8) as u64 + u32at(ptr, off + 12) as u64;

            MEMKB.store(kb, Ordering::Release);
        }

        if kind == MEMMAP && size >= 16 {
            let esize = u32at(ptr, off + 8) as usize;
            let mut pos = off + 16;
            let mut kb = 0u64;

            while esize >= 24 && pos + esize <= off + size {
                if u32at(ptr, pos + 16) == 1 {
                    kb += u64at(ptr, pos + 8) / 1024;
                }

                pos += esize;
            }

            if kb != 0 {
                MEMKB.store(kb, Ordering::Release);
            }
        }

        if kind == FB && size >= 32 {
            let addr = u64at(ptr, off + 8);
            let pitch = u32at(ptr, off + 16);
            let width = u32at(ptr, off + 20);
            let height = u32at(ptr, off + 24);
            let bpp = unsafe { *ptr.add(off + 28) };
            let typ = unsafe { *ptr.add(off + 29) };

            if typ == 1 {
                framebuffer::init(addr, width, height, pitch, bpp);
                return true;
            }
        }

        off += (size + 7) & !7;
    }

    false
}

fn disk() {
    match Rfs::mount() {
        Ok(_) => {}
        Err(()) => {
            let sectors = ata::sectors();

            if sectors != 0 && Rfs::blank().unwrap_or(false) && Rfs::format(sectors).is_ok() {
                let _ = Rfs::mount();
            }
        }
    }
}

pub fn deskregion(x: u32, y: u32, w: u32, h: u32) {
    let right = (x + w).min(framebuffer::width());
    let bottom = (y + h).min(framebuffer::height());
    let n = framebuffer::height().saturating_sub(1).max(1);

    for row in y..bottom {
        let r = 0x1B - (0x1B - 0x0A) * row / n;
        let g = 0x2A - (0x2A - 0x0F) * row / n;
        let b = 0x4A - (0x4A - 0x1A) * row / n;

        framebuffer::rect(x, row, right.saturating_sub(x), 1, (r << 16) | (g << 8) | b);
    }
}

fn desk() {
    deskregion(0, 0, framebuffer::width(), framebuffer::height());
}

fn paint(time: rtc::Time) {
    desk();
    windows::paint();
    bar::paint(time);
    dock::paint();
    framebuffer::flush();
}

fn act(action: bar::Act) {
    match action {
        bar::Act::Info => windows::open(apps::INFO),
        bar::Act::Shutdown => power::shutdown(),
        bar::Act::Reboot => power::reboot(),
        bar::Act::None => {}
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn kmain(magic: u32, info: u64) -> ! {
    interrupts::disable();

    mm::heap::init();
    gdt::load();
    idt::init();
    interrupts::init();
    pit::init();
    power::init();

    if magic != BOOT || !video(info) {
        loop {
            unsafe {
                asm!("hlt");
            }
        }
    }

    let mut time = rtc::now();

    paint(time);

    mouse::init();
    mouse::update();

    ata::init();
    disk();

    interrupts::enable();

    let mut sec = 0;

    loop {
        unsafe {
            asm!("hlt");
        }

        if power::poll() {
            power::shutdown();
        }

        let moved = mouse::update();

        if !mouse::pressed() {
            windows::release();
        }

        if moved {
            let (x, y) = mouse::pos();

            if bar::isopen() {
                mouse::hide();
                bar::hover(x, y);
                mouse::show();
            } else {
                mouse::hide();

                if !windows::dragging() {
                    dock::hover(x, y);
                }

                windows::drag(x, y);
                mouse::show();
            }
        }

        if let Some((x, y)) = mouse::click() {
            mouse::hide();

            let action = if bar::isopen() {
                bar::click(x, y)
            } else if windows::click(x, y) {
                bar::Act::None
            } else {
                let action = bar::click(x, y);

                if matches!(action, bar::Act::None)
                    && let Some(index) = dock::click(x, y)
                {
                    windows::open(index);
                }

                action
            };

            act(action);
            mouse::show();
        }

        let anim = dock::tick();
        let movedwindow = windows::dirty();
        let movedbar = bar::dirty();

        if movedwindow || movedbar {
            mouse::hide();
            paint(time);
            mouse::show();
        } else if anim {
            mouse::hide();
            dock::paint();
            dock::flush();
            mouse::show();
        }

        let tick = pit::ticks() / 100;

        if tick != sec {
            sec = tick;
            let now = rtc::now();

            if now != time {
                time = now;
                mouse::hide();
                bar::paint(time);
                framebuffer::flush();
                mouse::show();
            }
        }
    }
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {
        unsafe {
            asm!("cli; hlt");
        }
    }
}
