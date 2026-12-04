RynOS
=====

Small x86_64 OS for old and weak laptops.
Written in Rust and NASM.

![RynOS](docs/test003.png)

What works
----------

- top bar with clock and menu
- windows with drag
- RFS 1.1 filesystem
- PS/2 mouse and keyboard
- ATA disk
- ACPI shutdown and reboot
- and etc

Build and run
-------------

You need rustup nightly, nasm, qemu, grub-mkrescue and xorriso.

    ./build
    ./run

Hardware
--------

RynOS boot with GRUB on x86_64 with BIOS

It uses VESA framebuffer, PS/2, and ATA disk

UEFI only

Hardware
--------

RynOS boot with GRUB on x86_64 with BIOS

It uses VESA framebuffer, PS/2, and ATA disk

UEFI only

License
-------

GPL-2.0-only. See LICENSE file.
