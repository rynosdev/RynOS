/*
 * License: GPL-2.0-only
 * Copyright (C) 2026, rynosdev
 * file.rs
 * Rfs file data
 */

use super::bitmap;
use super::block::{self, BS};
use super::bytes::{get64, put64};
use super::inode::{DIRECT, Inode};
use super::sb::Super;

const PER: u64 = (BS / 8) as u64;

fn ptrread(block: u64, index: u64) -> Result<u64, ()> {
    let mut buf = [0u8; BS];
    block::read(block, &mut buf)?;
    Ok(get64(&buf, index as usize * 8))
}

fn ptrwrite(block: u64, index: u64, value: u64) -> Result<(), ()> {
    let mut buf = [0u8; BS];
    block::read(block, &mut buf)?;
    put64(&mut buf, index as usize * 8, value);
    block::write(block, &buf)
}

fn newblock(sup: &Super, node: &mut Inode) -> Result<u64, ()> {
    let block = bitmap::alloc(sup)?;

    block::write(block, &[0u8; BS])?;
    node.blocks += 1;
    Ok(block)
}

fn entry(sup: &Super, node: &mut Inode, block: u64, index: u64, alloc: bool) -> Result<u64, ()> {
    let value = ptrread(block, index)?;

    if value != 0 {
        return Ok(value);
    }

    if !alloc {
        return Err(());
    }

    let new = newblock(sup, node)?;
    ptrwrite(block, index, new)?;
    Ok(new)
}

pub fn map(sup: &Super, node: &mut Inode, index: u64, alloc: bool) -> Result<u64, ()> {
    if index < DIRECT as u64 {
        let slot = index as usize;

        if node.direct[slot] == 0 {
            if !alloc {
                return Err(());
            }

            node.direct[slot] = newblock(sup, node)?;
        }

        return Ok(node.direct[slot]);
    }

    let index = index - DIRECT as u64;

    if index < PER {
        if node.indirect == 0 {
            if !alloc {
                return Err(());
            }

            node.indirect = newblock(sup, node)?;
        }

        return entry(sup, node, node.indirect, index, alloc);
    }

    let index = index - PER;

    if index < PER * PER {
        if node.double == 0 {
            if !alloc {
                return Err(());
            }

            node.double = newblock(sup, node)?;
        }

        let outer = entry(sup, node, node.double, index / PER, alloc)?;
        return entry(sup, node, outer, index % PER, alloc);
    }

    let index = index - PER * PER;

    if index >= PER * PER * PER {
        return Err(());
    }

    if node.triple == 0 {
        if !alloc {
            return Err(());
        }

        node.triple = newblock(sup, node)?;
    }

    let mid = entry(sup, node, node.triple, index / (PER * PER), alloc)?;
    let low = entry(sup, node, mid, (index / PER) % PER, alloc)?;
    entry(sup, node, low, index % PER, alloc)
}

pub fn read(sup: &Super, node: &mut Inode, off: u64, buf: &mut [u8]) -> Result<usize, ()> {
    if off >= node.size {
        return Ok(0);
    }

    let mut done = 0;

    while done < buf.len() {
        let pos = off + done as u64;

        if pos >= node.size {
            break;
        }

        let index = pos / BS as u64;
        let start = (pos % BS as u64) as usize;
        let block = map(sup, node, index, false)?;
        let mut data = [0u8; BS];
        block::read(block, &mut data)?;

        let left = (buf.len() - done).min(BS - start);
        let left = left.min((node.size - pos) as usize);

        buf[done..done + left].copy_from_slice(&data[start..start + left]);
        done += left;
    }

    Ok(done)
}

pub fn write(sup: &Super, node: &mut Inode, off: u64, data: &[u8]) -> Result<usize, ()> {
    if off > node.size {
        let zeros = [0u8; BS];
        let mut pos = node.size;

        while pos < off {
            let take = ((off - pos) as usize).min(BS);

            write(sup, node, pos, &zeros[..take])?;
            pos += take as u64;
        }
    }

    let mut done = 0;

    while done < data.len() {
        let pos = off + done as u64;
        let index = pos / BS as u64;
        let start = (pos % BS as u64) as usize;
        let block = map(sup, node, index, true)?;
        let mut buf = [0u8; BS];
        block::read(block, &mut buf)?;

        let take = (data.len() - done).min(BS - start);

        buf[start..start + take].copy_from_slice(&data[done..done + take]);
        block::write(block, &buf)?;
        done += take;
    }

    if off + done as u64 > node.size {
        node.size = off + done as u64;
    }

    Ok(done)
}

fn freeind(sup: &Super, block: u64) -> Result<(), ()> {
    for index in 0..PER {
        let child = ptrread(block, index)?;

        if child != 0 {
            bitmap::free(sup, child)?;
        }
    }

    bitmap::free(sup, block)
}

fn freedbl(sup: &Super, block: u64) -> Result<(), ()> {
    for index in 0..PER {
        let child = ptrread(block, index)?;

        if child != 0 {
            freeind(sup, child)?;
        }
    }

    bitmap::free(sup, block)
}

fn freetbl(sup: &Super, block: u64) -> Result<(), ()> {
    for index in 0..PER {
        let child = ptrread(block, index)?;

        if child != 0 {
            freedbl(sup, child)?;
        }
    }

    bitmap::free(sup, block)
}

pub fn trunc(sup: &Super, node: &mut Inode) -> Result<(), ()> {
    for slot in node.direct.iter() {
        if *slot != 0 {
            bitmap::free(sup, *slot)?;
        }
    }

    if node.indirect != 0 {
        freeind(sup, node.indirect)?;
    }

    if node.double != 0 {
        freedbl(sup, node.double)?;
    }

    if node.triple != 0 {
        freetbl(sup, node.triple)?;
    }

    node.direct = [0; DIRECT];
    node.indirect = 0;
    node.double = 0;
    node.triple = 0;
    node.size = 0;
    node.blocks = 0;
    Ok(())
}
