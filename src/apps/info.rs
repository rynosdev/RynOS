/*
 * License: GPL-2.0-only
 * Copyright (C) 2026, rynosdev
 * info.rs
 * System info
 */

use crate::cpu::{cpuid, smbios};
use crate::drivers::ata::ata;
use crate::drivers::pci;
use crate::video::{font, framebuffer, ui::theme};

use super::{tile, Program};

pub const PROGRAM: Program = Program {
    name: "Info",
    w: 240,
    h: 230,
    icon: icon,
    paint: paint,
    click: click,
};

fn icon(x: u32, y: u32) {
    tile(x, y, theme::GRAY, theme::GRAY_LIGHT, theme::GRAY_DARK);
    framebuffer::rect(x + 18, y + 9, 4, 4, theme::WHITE);
    framebuffer::rect(x + 18, y + 16, 4, 15, theme::WHITE);
}

fn put<'a>(buf: &'a mut [u8; 64], parts: &[&str]) -> &'a str {
    let mut n = 0;

    for part in parts {
        for ch in part.bytes() {
            buf[n] = ch;
            n += 1;
        }
    }

    unsafe { core::str::from_utf8_unchecked(&buf[..n]) }
}

fn num(buf: &mut [u8; 10], value: u32) -> &str {
    let mut i = buf.len();
    let mut left = value;

    loop {
        i -= 1;
        buf[i] = b'0' + (left % 10) as u8;
        left /= 10;

        if left == 0 {
            break;
        }
    }

    unsafe { core::str::from_utf8_unchecked(&buf[i..]) }
}

fn hex(buf: &mut [u8; 4], value: u16) -> &str {
    const HEX: &[u8; 16] = b"0123456789abcdef";

    buf[0] = HEX[(value >> 12) as usize & 15];
    buf[1] = HEX[(value >> 8) as usize & 15];
    buf[2] = HEX[(value >> 4) as usize & 15];
    buf[3] = HEX[value as usize & 15];

    unsafe { core::str::from_utf8_unchecked(buf) }
}

fn vendor(v: u16) -> &'static str {
    match v {
        0x1234 => "Qemu",
        0x10de => "Nvidia",
        0x1002 => "Amd",
        0x8086 => "Intel",
        _ => "Gpu",
    }
}

fn ddr(kind: u8) -> &'static str {
    match kind {
        0x0F => "ddr",
        0x15 => "ddr2",
        0x18 => "ddr3",
        0x19 => "ddr4",
        _ => "ram",
    }
}

pub fn paint(x: u32, y: u32, w: u32, _: u32) {
    let mut vendor_buf = [0u8; 12];
    let mut dbuf = [0u8; 10];
    let mut sbuf = [0u8; 10];
    let mut vh = [0u8; 4];
    let mut dh = [0u8; 4];
    let mut diskbuf = [0u8; 64];
    let mut gpubuf = [0u8; 64];
    let mut rambuf = [0u8; 64];
    let mut osbuf = [0u8; 64];

    let cpu = cpuid::vendor(&mut vendor_buf);

    let sectors = ata::sectors() / 2048;
    let (dsize, dunit) = if sectors >= 1024 {
        (sectors / 1024, "GB")
    } else {
        (sectors, "MB")
    };
    let disk = put(
        &mut diskbuf,
        &[num(&mut dbuf, dsize as u32), " ", dunit],
    );

    let gpu = match pci::gpu() {
        Some((v, d)) => put(
            &mut gpubuf,
            &[vendor(v), " ", hex(&mut vh, v), ":", hex(&mut dh, d)],
        ),
        None => "none",
    };

    let kb = crate::memkb();
    let mb = kb / 1024;
    let (rsize, runit) = if mb >= 1024 {
        (mb / 1024, "GB")
    } else {
        (mb, "MB")
    };
    let size = num(&mut dbuf, rsize as u32);
    let ram = match smbios::ram() {
        Some(r) => put(
            &mut rambuf,
            &[size, " ", runit, " ", num(&mut sbuf, r.speed as u32), " mhz ", ddr(r.kind)],
        ),
        None => put(&mut rambuf, &[size, " ", runit, " unknown"]),
    };

    framebuffer::rect(x, y, w, 230, theme::WHITE);
    framebuffer::rect(x, y + 8, w, 1, theme::TOP_LINE);

    let names = ["OS", "CPU", "GPU", "DISK", "RAM"];
    let os = put(&mut osbuf, &["RynOS ", env!("CARGO_PKG_VERSION")]);
    let values = [os, cpu, gpu, disk, ram];

    for i in 0..names.len() {
        let row = y + 18 + i as u32 * 40;

        font::text(x + 10, row, names[i], theme::TEXT);
        font::text(x + 10, row + 18, values[i], theme::INK);
    }
}

pub fn click(_: i32, _: i32) -> bool {
    false
}
