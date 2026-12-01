/*
 * License: GPL-2.0-only
 * Copyright (C) 2026, rynosdev
 * ata.rs
 * Ata disk
 */

use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use crate::io::port::{read16, readport, write16, writeport};

const DATA: u16 = 0x1F0;
const COUNT: u16 = 0x1F2;
const LBA0: u16 = 0x1F3;
const LBA1: u16 = 0x1F4;
const LBA2: u16 = 0x1F5;
const DRIVE: u16 = 0x1F6;
const STATUS: u16 = 0x1F7;
const CONTROL: u16 = 0x3F6;

const ERR: u8 = 0x01;
const DRQ: u8 = 0x08;
const BSY: u8 = 0x80;

const READ: u8 = 0x20;
const WRITE: u8 = 0x30;
const FLUSH: u8 = 0xE7;
const IDENTIFY: u8 = 0xEC;
const READ48: u8 = 0x24;
const WRITE48: u8 = 0x34;

static READY: AtomicBool = AtomicBool::new(false);
static WIDE: AtomicBool = AtomicBool::new(false);
static SECTORS: AtomicU64 = AtomicU64::new(0);

fn delay() {
    for _ in 0..4 {
        let _ = readport(STATUS);
    }
}

fn waitbusy() -> Result<(), ()> {
    for _ in 0..1_000_000 {
        let status = readport(STATUS);

        if status == 0xFF {
            return Err(());
        }

        if status & BSY == 0 {
            return if status & ERR != 0 { Err(()) } else { Ok(()) };
        }
    }

    Err(())
}

fn waitdrq() -> Result<(), ()> {
    for _ in 0..1_000_000 {
        let status = readport(STATUS);

        if status == 0xFF {
            return Err(());
        }

        if status & BSY == 0 {
            if status & ERR != 0 {
                return Err(());
            }

            if status & DRQ != 0 {
                return Ok(());
            }
        }
    }

    Err(())
}

fn send(lba: u64, count: u16, cmd: u8) -> Result<(), ()> {
    if WIDE.load(Ordering::Acquire) {
        writeport(DRIVE, 0x40);
        delay();
        writeport(COUNT, (count >> 8) as u8);
        writeport(LBA0, (lba >> 24) as u8);
        writeport(LBA1, (lba >> 32) as u8);
        writeport(LBA2, (lba >> 40) as u8);
        writeport(COUNT, count as u8);
        writeport(LBA0, lba as u8);
        writeport(LBA1, (lba >> 8) as u8);
        writeport(LBA2, (lba >> 16) as u8);
        writeport(STATUS, cmd);
    } else {
        if lba > 0x0FFF_FFFF {
            return Err(());
        }

        writeport(DRIVE, 0xE0 | ((lba >> 24) as u8 & 0x0F));
        delay();
        waitbusy()?;
        writeport(COUNT, count as u8);
        writeport(LBA0, lba as u8);
        writeport(LBA1, (lba >> 8) as u8);
        writeport(LBA2, (lba >> 16) as u8);
        writeport(STATUS, cmd);
    }

    delay();
    Ok(())
}

pub fn init() {
    READY.store(false, Ordering::Release);

    writeport(CONTROL, 0x04);
    delay();
    writeport(CONTROL, 0x00);
    delay();

    if waitbusy().is_err() {
        return;
    }

    writeport(DRIVE, 0xA0);
    delay();
    writeport(COUNT, 0);
    writeport(LBA0, 0);
    writeport(LBA1, 0);
    writeport(LBA2, 0);
    writeport(STATUS, IDENTIFY);
    delay();

    if waitdrq().is_err() {
        return;
    }

    let mut id = [0u16; 256];
    for word in id.iter_mut() {
        *word = read16(DATA);
    }

    let wide = id[83] & (1 << 10) != 0;
    let mut sectors = id[60] as u64 | (id[61] as u64) << 16;

    if wide {
        sectors = id[100] as u64
            | (id[101] as u64) << 16
            | (id[102] as u64) << 32
            | (id[103] as u64) << 48;
    }

    if sectors == 0 {
        return;
    }

    if !wide && sectors > 0x0FFF_FFFF {
        sectors = 0x0FFF_FFFF;
    }

    WIDE.store(wide, Ordering::Release);
    SECTORS.store(sectors, Ordering::Release);
    READY.store(true, Ordering::Release);
}

pub fn sectors() -> u64 {
    SECTORS.load(Ordering::Acquire)
}

pub fn readbuf(lba: u64, buf: &mut [u8]) -> Result<(), ()> {
    if !READY.load(Ordering::Acquire) || buf.is_empty() || buf.len() % 512 != 0 {
        return Err(());
    }

    let cmd = if WIDE.load(Ordering::Acquire) { READ48 } else { READ };
    let mut done = 0;

    while done < buf.len() {
        let left = (buf.len() - done) / 512;
        let count = left.min(64);

        send(lba + (done / 512) as u64, count as u16, cmd)?;

        for sector in 0..count {
            waitdrq()?;
            let at = done + sector * 512;

            for i in 0..256 {
                let word = read16(DATA);
                buf[at + i * 2] = word as u8;
                buf[at + i * 2 + 1] = (word >> 8) as u8;
            }
        }

        done += count * 512;
    }

    Ok(())
}

pub fn writebuf(lba: u64, buf: &[u8]) -> Result<(), ()> {
    if !READY.load(Ordering::Acquire) || buf.is_empty() || buf.len() % 512 != 0 {
        return Err(());
    }

    let cmd = if WIDE.load(Ordering::Acquire) { WRITE48 } else { WRITE };
    let mut done = 0;

    while done < buf.len() {
        let left = (buf.len() - done) / 512;
        let count = left.min(64);

        send(lba + (done / 512) as u64, count as u16, cmd)?;

        for sector in 0..count {
            waitdrq()?;
            let at = done + sector * 512;

            for i in 0..256 {
                let word = buf[at + i * 2] as u16 | (buf[at + i * 2 + 1] as u16) << 8;
                write16(DATA, word);
            }
        }

        done += count * 512;
    }

    writeport(STATUS, FLUSH);
    delay();
    waitbusy()
}
