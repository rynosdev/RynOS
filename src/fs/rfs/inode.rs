/*
 * License: GPL-2.0-only
 * Copyright (C) 2026, rynosdev
 * inode.rs
 * Rfs inode
 */

use super::block::{self, BS};
use super::bytes::{get16, get64, put16, put64};
use super::sb::{ISIZE, Super};

pub use super::sb::DIR;

pub const DIRECT: usize = 8;
const PER: u64 = BS as u64 / ISIZE;

#[derive(Clone, Copy)]
pub struct Inode {
    pub mode: u16,
    pub links: u16,
    pub size: u64,
    pub blocks: u64,
    pub direct: [u64; DIRECT],
    pub indirect: u64,
    pub double: u64,
    pub triple: u64,
    pub mtime: u32,
}

impl Inode {
    pub fn new(mode: u16) -> Self {
        Self {
            mode,
            links: 0,
            size: 0,
            blocks: 0,
            direct: [0; DIRECT],
            indirect: 0,
            double: 0,
            triple: 0,
            mtime: 0,
        }
    }
}

pub fn read(sup: &Super, ino: u64) -> Result<Inode, ()> {
    if ino == 0 || ino >= sup.inodes {
        return Err(());
    }

    let mut buf = [0u8; BS];
    block::read(sup.itab + ino / PER, &mut buf)?;

    let off = (ino % PER) as usize * ISIZE as usize;
    let mut direct = [0u64; DIRECT];

    for (i, value) in direct.iter_mut().enumerate() {
        *value = get64(&buf, off + 24 + i * 8);
    }

    Ok(Inode {
        mode: get16(&buf, off),
        links: get16(&buf, off + 2),
        size: get64(&buf, off + 8),
        blocks: get64(&buf, off + 16),
        direct,
        indirect: get64(&buf, off + 88),
        double: get64(&buf, off + 96),
        triple: get64(&buf, off + 104),
        mtime: get64(&buf, off + 112) as u32,
    })
}

pub fn write(sup: &Super, ino: u64, node: &Inode) -> Result<(), ()> {
    if ino == 0 || ino >= sup.inodes {
        return Err(());
    }

    let mut buf = [0u8; BS];
    block::read(sup.itab + ino / PER, &mut buf)?;

    let off = (ino % PER) as usize * ISIZE as usize;

    put16(&mut buf, off, node.mode);
    put16(&mut buf, off + 2, node.links);
    put64(&mut buf, off + 8, node.size);
    put64(&mut buf, off + 16, node.blocks);

    for (i, value) in node.direct.iter().enumerate() {
        put64(&mut buf, off + 24 + i * 8, *value);
    }

    put64(&mut buf, off + 88, node.indirect);
    put64(&mut buf, off + 96, node.double);
    put64(&mut buf, off + 104, node.triple);
    put64(&mut buf, off + 112, node.mtime as u64);

    block::write(sup.itab + ino / PER, &buf)
}
