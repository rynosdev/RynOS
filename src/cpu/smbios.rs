/*
 * License: GPL-2.0-only
 * Copyright (C) 2026, rynosdev
 * smbios.rs
 * Memory info
 */

use core::ptr::read_unaligned;

pub struct Ram {
    pub speed: u16,
    pub kind: u8,
}

fn byte(addr: usize) -> u8 {
    unsafe { read_unaligned(addr as *const u8) }
}

fn word(addr: usize) -> u16 {
    unsafe { read_unaligned(addr as *const u16) }
}

fn dword(addr: usize) -> u32 {
    unsafe { read_unaligned(addr as *const u32) }
}

fn find() -> Option<usize> {
    let mut addr = 0xF0000;

    while addr < 0x100000 {
        if byte(addr) == b'_'
            && byte(addr + 1) == b'S'
            && byte(addr + 2) == b'M'
            && byte(addr + 3) == b'_'
        {
            return Some(dword(addr + 0x16) as usize);
        }

        addr += 16;
    }

    None
}

pub fn ram() -> Option<Ram> {
    let base = find()?;
    let end = base + word(base + 0x14) as usize;
    let mut cur = base;

    while cur + 4 < end {
        let kind = byte(cur);
        let len = byte(cur + 1) as usize;

        if len < 4 || cur + len + 2 >= end {
            break;
        }

        if kind == 17 && len > 0x16 {
            let speed = word(cur + 0x14);
            let ddr = byte(cur + 0x11);

            if speed != 0 && ddr != 0 {
                return Some(Ram { speed, kind: ddr });
            }
        }

        let mut next = cur + len;

        while next + 2 < end && (byte(next) != 0 || byte(next + 1) != 0) {
            next += 1;
        }

        cur = next + 2;
    }

    None
}
