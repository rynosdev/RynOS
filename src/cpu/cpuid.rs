/*
 * License: GPL-2.0-only
 * Copyright (C) 2026, rynosdev
 * cpuid.rs
 * Cpu id
 */

use core::arch::x86_64::__cpuid;

pub fn vendor<'a>(buf: &'a mut [u8; 12]) -> &'a str {
    let r = __cpuid(0);

    buf[0..4].copy_from_slice(&r.ebx.to_le_bytes());
    buf[4..8].copy_from_slice(&r.edx.to_le_bytes());
    buf[8..12].copy_from_slice(&r.ecx.to_le_bytes());

    unsafe { core::str::from_utf8_unchecked(buf) }
}
