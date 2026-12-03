/*
 * License: GPL-2.0-only
 * Copyright (C) 2026, rynosdev
 * pci.rs
 * Pci scan
 */

use crate::io::port::{read32, write32};

const ADDR: u16 = 0xCF8;
const DATA: u16 = 0xCFC;

fn read(bus: u32, slot: u32, func: u32, off: u32) -> u32 {
    let addr = 0x8000_0000 | (bus << 16) | (slot << 11) | (func << 8) | (off & 0xFC);

    write32(ADDR, addr);
    read32(DATA)
}

pub fn gpu() -> Option<(u16, u16)> {
    for bus in 0..8 {
        for slot in 0..32 {
            for func in 0..8 {
                let id = read(bus, slot, func, 0);

                if id == 0xFFFF_FFFF || id & 0xFFFF == 0xFFFF {
                    continue;
                }

                let class = read(bus, slot, func, 8) >> 24;

                if class == 0x03 {
                    return Some((id as u16, (id >> 16) as u16));
                }
            }
        }
    }

    None
}
