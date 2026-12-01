/*
 * License: GPL-2.0-only
 * Copyright (C) 2026, rynosdev
 * path.rs
 * Rfs paths
 */

use super::dir::{self, NAMELEN};
use super::inode;
use super::sb::Super;

pub fn resolve(sup: &Super, path: &str) -> Result<u64, ()> {
    let mut ino = sup.root;

    for part in path.split('/') {
        if part.is_empty() {
            continue;
        }

        let mut node = inode::read(sup, ino)?;

        if node.mode != inode::DIR {
            return Err(());
        }

        ino = dir::lookup(sup, &mut node, part)?.ok_or(())?;
    }

    Ok(ino)
}

pub fn split(path: &str) -> Result<(&str, &str), ()> {
    let cut = path.rfind('/').map_or(0, |i| i + 1);
    let name = &path[cut..];

    if name.is_empty() {
        return Err(());
    }

    let dir = if cut == 0 { "/" } else { &path[..cut] };

    Ok((dir, name))
}

pub fn okname(name: &str) -> bool {
    !name.is_empty() && name.len() <= NAMELEN && name != "." && name != ".."
}
