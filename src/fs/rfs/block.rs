/*
 * License: GPL-2.0-only
 * Copyright (C) 2026, rynosdev
 * block.rs
 * Rfs block cache
 */

use crate::drivers::ata::ata;

pub const BS: usize = 4096;
const CNT: usize = 32;

#[derive(Clone, Copy)]
struct Slot {
    block: u64,
    data: [u8; BS],
}

static mut CACHE: [Slot; CNT] = [Slot {
    block: u64::MAX,
    data: [0; BS],
}; CNT];

fn cache() -> *mut [Slot; CNT] {
    &raw mut CACHE
}

fn slot(block: u64) -> usize {
    (block as usize) % CNT
}

pub fn read(block: u64, buf: &mut [u8; BS]) -> Result<(), ()> {
    let index = slot(block);

    unsafe {
        let entry = &mut (*cache())[index];

        if entry.block == block {
            buf.copy_from_slice(&entry.data);
            return Ok(());
        }
    }

    let mut data = [0u8; BS];
    ata::readbuf(block * (BS as u64 / 512), &mut data)?;

    unsafe {
        let entry = &mut (*cache())[index];
        entry.block = block;
        entry.data = data;
    }

    buf.copy_from_slice(&data);
    Ok(())
}

pub fn write(block: u64, buf: &[u8; BS]) -> Result<(), ()> {
    ata::writebuf(block * (BS as u64 / 512), buf)?;

    let index = slot(block);

    unsafe {
        let entry = &mut (*cache())[index];
        entry.block = block;
        entry.data.copy_from_slice(buf);
    }

    Ok(())
}

pub fn zero(from: u64, count: u64) -> Result<(), ()> {
    let data = [0u8; BS];

    for block in from..from + count {
        write(block, &data)?;
    }

    Ok(())
}
