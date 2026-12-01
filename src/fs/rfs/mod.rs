/*
 * License: GPL-2.0-only
 * Copyright (C) 2026, rynosdev
 * mod.rs
 * Rfs 1.1
 */

#![allow(dead_code)]

pub mod bitmap;
pub mod block;
pub mod bytes;
pub mod dir;
pub mod file;
pub mod inode;
pub mod path;
pub mod sb;

use sb::Super;

pub use sb::{DIR, FILE};

pub struct Rfs {
    sup: Super,
}

fn allocino(sup: &Super) -> Result<u64, ()> {
    let ino = bitmap::find(sup.imap, 1, sup.inodes)?.ok_or(())?;

    bitmap::set(sup.imap, sup.inodes, ino, true)?;
    Ok(ino)
}

impl Rfs {
    pub fn format(blocks: u64) -> Result<(), ()> {
        let sup = sb::geom(blocks).ok_or(())?;

        block::zero(0, sup.data)?;
        bitmap::mark(&sup, 0, sup.data)?;
        bitmap::set(sup.imap, sup.inodes, sup.root, true)?;

        let block = bitmap::alloc(&sup)?;
        let mut root = inode::Inode::new(DIR);

        root.links = 2;
        root.size = block::BS as u64;
        root.blocks = 1;
        root.direct[0] = block;

        inode::write(&sup, sup.root, &root)?;

        let mut buf = [0u8; block::BS];

        dir::put(&mut buf, 0, sup.root, DIR, ".");
        dir::put(&mut buf, 1, sup.root, DIR, "..");
        block::write(block, &buf)?;

        sb::write(&sup)
    }

    pub fn blank() -> Result<bool, ()> {
        sb::blank()
    }

    pub fn mount() -> Result<Self, ()> {
        let sup = sb::read()?;
        let root = inode::read(&sup, sup.root)?;

        if root.mode != DIR {
            return Err(());
        }

        Ok(Self { sup })
    }

    pub fn resolve(&self, path: &str) -> Result<u64, ()> {
        path::resolve(&self.sup, path)
    }

    pub fn create(&self, path: &str) -> Result<u64, ()> {
        let (dirpath, name) = path::split(path)?;

        if !path::okname(name) {
            return Err(());
        }

        let dirino = path::resolve(&self.sup, dirpath)?;
        let mut parent = inode::read(&self.sup, dirino)?;

        if parent.mode != DIR || dir::lookup(&self.sup, &mut parent, name)?.is_some() {
            return Err(());
        }

        let ino = allocino(&self.sup)?;
        let mut node = inode::Inode::new(FILE);

        node.links = 1;
        inode::write(&self.sup, ino, &node)?;
        dir::add(&self.sup, &mut parent, name, ino, FILE)?;
        inode::write(&self.sup, dirino, &parent)?;
        Ok(ino)
    }

    pub fn mkdir(&self, path: &str) -> Result<u64, ()> {
        let (dirpath, name) = path::split(path)?;

        if !path::okname(name) {
            return Err(());
        }

        let dirino = path::resolve(&self.sup, dirpath)?;
        let mut parent = inode::read(&self.sup, dirino)?;

        if parent.mode != DIR || dir::lookup(&self.sup, &mut parent, name)?.is_some() {
            return Err(());
        }

        let ino = allocino(&self.sup)?;
        let mut node = inode::Inode::new(DIR);

        node.links = 2;
        node.size = block::BS as u64;
        let block = file::map(&self.sup, &mut node, 0, true)?;

        let mut buf = [0u8; block::BS];

        dir::put(&mut buf, 0, ino, DIR, ".");
        dir::put(&mut buf, 1, dirino, DIR, "..");
        block::write(block, &buf)?;

        inode::write(&self.sup, ino, &node)?;
        dir::add(&self.sup, &mut parent, name, ino, DIR)?;
        parent.links += 1;
        inode::write(&self.sup, dirino, &parent)?;
        Ok(ino)
    }

    pub fn unlink(&self, path: &str) -> Result<(), ()> {
        let (dirpath, name) = path::split(path)?;
        let dirino = path::resolve(&self.sup, dirpath)?;
        let mut parent = inode::read(&self.sup, dirino)?;

        if parent.mode != DIR {
            return Err(());
        }

        let ino = dir::lookup(&self.sup, &mut parent, name)?.ok_or(())?;
        let mut node = inode::read(&self.sup, ino)?;

        if node.mode != FILE {
            return Err(());
        }

        dir::remove(&self.sup, &mut parent, name)?;
        inode::write(&self.sup, dirino, &parent)?;

        node.links = node.links.saturating_sub(1);

        if node.links == 0 {
            file::trunc(&self.sup, &mut node)?;
            bitmap::set(self.sup.imap, self.sup.inodes, ino, false)
        } else {
            inode::write(&self.sup, ino, &node)
        }
    }

    pub fn rmdir(&self, path: &str) -> Result<(), ()> {
        let (dirpath, name) = path::split(path)?;
        let dirino = path::resolve(&self.sup, dirpath)?;
        let mut parent = inode::read(&self.sup, dirino)?;

        if parent.mode != DIR {
            return Err(());
        }

        let ino = dir::lookup(&self.sup, &mut parent, name)?.ok_or(())?;

        if ino == self.sup.root {
            return Err(());
        }

        let mut node = inode::read(&self.sup, ino)?;

        if node.mode != DIR || !dir::empty(&self.sup, &mut node)? {
            return Err(());
        }

        dir::remove(&self.sup, &mut parent, name)?;
        parent.links = parent.links.saturating_sub(1);
        inode::write(&self.sup, dirino, &parent)?;
        file::trunc(&self.sup, &mut node)?;
        bitmap::set(self.sup.imap, self.sup.inodes, ino, false)
    }

    pub fn rename(&self, from: &str, to: &str) -> Result<(), ()> {
        let (fromdir, fromname) = path::split(from)?;
        let (todir, toname) = path::split(to)?;

        if !path::okname(toname) {
            return Err(());
        }

        let fromino = path::resolve(&self.sup, fromdir)?;
        let toino = path::resolve(&self.sup, todir)?;
        let mut fromparent = inode::read(&self.sup, fromino)?;
        let mut toparent = inode::read(&self.sup, toino)?;
        let ino = dir::lookup(&self.sup, &mut fromparent, fromname)?.ok_or(())?;

        if dir::lookup(&self.sup, &mut toparent, toname)?.is_some() {
            return Err(());
        }

        let node = inode::read(&self.sup, ino)?;

        dir::remove(&self.sup, &mut fromparent, fromname)?;
        dir::add(&self.sup, &mut toparent, toname, ino, node.mode)?;
        inode::write(&self.sup, fromino, &fromparent)?;

        if toino != fromino {
            inode::write(&self.sup, toino, &toparent)?;
        }

        Ok(())
    }

    pub fn read(&self, ino: u64, off: u64, buf: &mut [u8]) -> Result<usize, ()> {
        let mut node = inode::read(&self.sup, ino)?;

        file::read(&self.sup, &mut node, off, buf)
    }

    pub fn write(&self, ino: u64, off: u64, data: &[u8]) -> Result<usize, ()> {
        let mut node = inode::read(&self.sup, ino)?;
        let done = file::write(&self.sup, &mut node, off, data)?;

        inode::write(&self.sup, ino, &node)?;
        Ok(done)
    }

    pub fn size(&self, ino: u64) -> Result<u64, ()> {
        Ok(inode::read(&self.sup, ino)?.size)
    }

    pub fn mode(&self, ino: u64) -> Result<u16, ()> {
        Ok(inode::read(&self.sup, ino)?.mode)
    }

    pub fn list(&self, path: &str, f: impl FnMut(&str, u64, u16)) -> Result<(), ()> {
        let ino = self.resolve(path)?;
        let mut node = inode::read(&self.sup, ino)?;

        if node.mode != DIR {
            return Err(());
        }

        dir::list(&self.sup, &mut node, f)
    }

    pub fn trunc(&self, ino: u64) -> Result<(), ()> {
        let mut node = inode::read(&self.sup, ino)?;

        file::trunc(&self.sup, &mut node)?;
        inode::write(&self.sup, ino, &node)
    }
}
