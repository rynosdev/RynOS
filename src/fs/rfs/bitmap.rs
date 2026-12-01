/*
 * License: GPL-2.0-only
 * Copyright (C) 2026, rynosdev
 * bitmap.rs
 * Rfs bitmaps
 */

use core::sync::atomic::{AtomicU64, Ordering};

use super::block::{self, BS};
use super::sb::Super;

const BITS: u64 = (BS * 8) as u64;

static NEXT: AtomicU64 = AtomicU64::new(0);

pub fn set(start: u64, count: u64, index: u64, value: bool) -> Result<(), ()> {
    if index >= count {
        return Err(());
    }

    let mut buf = [0u8; BS];
    let lba = start + index / BITS;
    block::read(lba, &mut buf)?;

    let byte = ((index % BITS) / 8) as usize;
    let mask = 1u8 << (index % 8);

    if value {
        buf[byte] |= mask;
    } else {
        buf[byte] &= !mask;
    }

    block::write(lba, &buf)
}

pub fn find(start: u64, from: u64, to: u64) -> Result<Option<u64>, ()> {
    let mut buf = [0u8; BS];
    let mut lba = u64::MAX;

    for index in from..to {
        let sector = start + index / BITS;

        if sector != lba {
            block::read(sector, &mut buf)?;
            lba = sector;
        }

        let byte = buf[((index % BITS) / 8) as usize];

        if byte & (1u8 << (index % 8)) == 0 {
            return Ok(Some(index));
        }
    }

    Ok(None)
}

pub fn mark(sup: &Super, from: u64, to: u64) -> Result<(), ()> {
    let mut index = from;

    while index < to {
        let lba = sup.bmap + index / BITS;
        let end = to.min((lba - sup.bmap) * BITS + BITS);
        let mut buf = [0u8; BS];
        block::read(lba, &mut buf)?;

        while index < end {
            let byte = ((index % BITS) / 8) as usize;
            buf[byte] |= 1u8 << (index % 8);
            index += 1;
        }

        block::write(lba, &buf)?;
    }

    Ok(())
}

pub fn alloc(sup: &Super) -> Result<u64, ()> {
    let hint = NEXT.load(Ordering::Acquire).clamp(sup.data, sup.blocks);
    let found = match find(sup.bmap, hint, sup.blocks)? {
        Some(block) => Some(block),
        None => find(sup.bmap, sup.data, hint)?,
    };

    let block = found.ok_or(())?;

    set(sup.bmap, sup.blocks, block, true)?;
    NEXT.store(block + 1, Ordering::Release);
    Ok(block)
}

pub fn free(sup: &Super, block: u64) -> Result<(), ()> {
    set(sup.bmap, sup.blocks, block, false)
}
