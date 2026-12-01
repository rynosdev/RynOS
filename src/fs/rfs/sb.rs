/*
 * License: GPL-2.0-only
 * Copyright (C) 2026, rynosdev
 * sb.rs
 * Rfs superblock
 */

use super::block::{self, BS};
use super::bytes::{get16, get32, get64, put16, put32, put64};

pub const MAGIC: [u8; 8] = *b"RYNFS011";
pub const MAJOR: u16 = 1;
pub const MINOR: u16 = 1;
pub const ISIZE: u64 = 128;
pub const FILE: u16 = 1;
pub const DIR: u16 = 2;

#[derive(Clone, Copy)]
pub struct Super {
    pub blocks: u64,
    pub root: u64,
    pub inodes: u64,
    pub bmap: u64,
    pub imap: u64,
    pub itab: u64,
    pub data: u64,
}

fn divup(value: u64, by: u64) -> u64 {
    (value + by - 1) / by
}

pub fn geom(blocks: u64) -> Option<Super> {
    if blocks < 64 {
        return None;
    }

    let mut inodes = blocks / 32;

    if inodes < 256 {
        inodes = 256;
    }

    if inodes > 1_000_000 {
        inodes = 1_000_000;
    }

    let bmap = 1;
    let imap = bmap + divup(blocks, 8 * BS as u64);
    let itab = imap + divup(inodes, 8 * BS as u64);
    let data = itab + divup(inodes * ISIZE, BS as u64);

    if data.checked_add(8)? >= blocks {
        return None;
    }

    Some(Super {
        blocks,
        root: 1,
        inodes,
        bmap,
        imap,
        itab,
        data,
    })
}

pub fn read() -> Result<Super, ()> {
    let mut buf = [0u8; BS];
    block::read(0, &mut buf)?;

    if buf[0..8] != MAGIC {
        return Err(());
    }

    if get16(&buf, 8) != MAJOR || get16(&buf, 10) != MINOR {
        return Err(());
    }

    if get32(&buf, 12) as u64 != BS as u64 {
        return Err(());
    }

    let sup = Super {
        blocks: get64(&buf, 16),
        root: get64(&buf, 24),
        inodes: get64(&buf, 32),
        bmap: get64(&buf, 40),
        imap: get64(&buf, 48),
        itab: get64(&buf, 56),
        data: get64(&buf, 64),
    };

    if sup.blocks < 64 || sup.root == 0 || sup.inodes < 2 || sup.data >= sup.blocks {
        return Err(());
    }

    Ok(sup)
}

pub fn blank() -> Result<bool, ()> {
    let mut buf = [0u8; BS];
    block::read(0, &mut buf)?;
    Ok(buf[0..8] != MAGIC)
}

pub fn write(sup: &Super) -> Result<(), ()> {
    let mut buf = [0u8; BS];

    buf[0..8].copy_from_slice(&MAGIC);
    put16(&mut buf, 8, MAJOR);
    put16(&mut buf, 10, MINOR);
    put32(&mut buf, 12, BS as u32);
    put64(&mut buf, 16, sup.blocks);
    put64(&mut buf, 24, sup.root);
    put64(&mut buf, 32, sup.inodes);
    put64(&mut buf, 40, sup.bmap);
    put64(&mut buf, 48, sup.imap);
    put64(&mut buf, 56, sup.itab);
    put64(&mut buf, 64, sup.data);
    put64(&mut buf, 72, ISIZE);

    block::write(0, &buf)
}
