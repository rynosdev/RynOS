/*
 * License: GPL-2.0-only
 * Copyright (C) 2026, rynosdev
 * dir.rs
 * Rfs directories
 */

use core::str;

use super::block::{self, BS};
use super::bytes::{get16, get64, put16, put64};
use super::file;
use super::inode::Inode;
use super::sb::Super;

pub const ESIZE: usize = 128;
pub const NAMELEN: usize = 108;
const PER: u64 = BS as u64 / ESIZE as u64;

pub fn put(buf: &mut [u8], slot: u64, ino: u64, kind: u16, name: &str) {
    let off = slot as usize * ESIZE;

    put64(buf, off, ino);
    put16(buf, off + 8, kind);
    put16(buf, off + 10, name.len() as u16);
    buf[off + 12..off + 12 + name.len()].copy_from_slice(name.as_bytes());
}

fn entry(buf: &[u8], slot: u64) -> (u64, u16, &str) {
    let off = slot as usize * ESIZE;
    let len = get16(buf, off + 10) as usize;
    let name = str::from_utf8(&buf[off + 12..off + 12 + len]).unwrap_or("");

    (get64(buf, off), get16(buf, off + 8), name)
}

fn blocks(node: &Inode) -> u64 {
    node.size / BS as u64
}

pub fn lookup(sup: &Super, node: &mut Inode, name: &str) -> Result<Option<u64>, ()> {
    for index in 0..blocks(node) {
        let block = file::map(sup, node, index, false)?;
        let mut buf = [0u8; BS];
        block::read(block, &mut buf)?;

        for slot in 0..PER {
            let (ino, _, text) = entry(&buf, slot);

            if ino != 0 && text == name {
                return Ok(Some(ino));
            }
        }
    }

    Ok(None)
}

pub fn add(
    sup: &Super,
    node: &mut Inode,
    name: &str,
    ino: u64,
    kind: u16,
) -> Result<(), ()> {
    for index in 0..blocks(node) {
        let block = file::map(sup, node, index, false)?;
        let mut buf = [0u8; BS];
        block::read(block, &mut buf)?;

        for slot in 0..PER {
            if get64(&buf, slot as usize * ESIZE) == 0 {
                put(&mut buf, slot, ino, kind, name);
                return block::write(block, &buf);
            }
        }
    }

    let index = blocks(node);
    let block = file::map(sup, node, index, true)?;
    let mut buf = [0u8; BS];

    node.size += BS as u64;
    put(&mut buf, 0, ino, kind, name);
    block::write(block, &buf)
}

pub fn remove(sup: &Super, node: &mut Inode, name: &str) -> Result<(), ()> {
    for index in 0..blocks(node) {
        let block = file::map(sup, node, index, false)?;
        let mut buf = [0u8; BS];
        block::read(block, &mut buf)?;

        for slot in 0..PER {
            let (ino, _, text) = entry(&buf, slot);

            if ino != 0 && text == name {
                put64(&mut buf, slot as usize * ESIZE, 0);
                return block::write(block, &buf);
            }
        }
    }

    Err(())
}

pub fn empty(sup: &Super, node: &mut Inode) -> Result<bool, ()> {
    for index in 0..blocks(node) {
        let block = file::map(sup, node, index, false)?;
        let mut buf = [0u8; BS];
        block::read(block, &mut buf)?;

        for slot in 0..PER {
            let (ino, _, text) = entry(&buf, slot);

            if ino != 0 && text != "." && text != ".." {
                return Ok(false);
            }
        }
    }

    Ok(true)
}

pub fn list(
    sup: &Super,
    node: &mut Inode,
    mut f: impl FnMut(&str, u64, u16),
) -> Result<(), ()> {
    for index in 0..blocks(node) {
        let block = file::map(sup, node, index, false)?;
        let mut buf = [0u8; BS];
        block::read(block, &mut buf)?;

        for slot in 0..PER {
            let (ino, kind, text) = entry(&buf, slot);

            if ino != 0 && text != "." && text != ".." {
                f(text, ino, kind);
            }
        }
    }

    Ok(())
}
