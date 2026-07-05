//! PS/2 键盘驱动——轮询读 scancode，翻译为 Key 事件。

use core::arch::asm;

const PS2_DATA: u16 = 0x60;
const PS2_STATUS: u16 = 0x64;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Char(u8),
    Up,
    Down,
    F1,
    F2,
    F3,
    Unknown,
}

/// 非阻塞读键；无键可读时返回 None
pub fn try_read() -> Option<Key> {
    if !data_ready() {
        return None;
    }
    let sc = unsafe { inb(PS2_DATA) };
    if sc == 0xE0 {
        while !data_ready() {}
        let sc2 = unsafe { inb(PS2_DATA) };
        Some(decode_extended(sc2))
    } else {
        Some(decode_normal(sc))
    }
}

// ── 内部 ────────────────────────────────────────

fn data_ready() -> bool {
    unsafe { inb(PS2_STATUS) & 1 != 0 }
}

fn decode_normal(sc: u8) -> Key {
    match sc {
        0x3B => Key::F1,
        0x3C => Key::F2,
        0x3D => Key::F3,
        b if (0x20..=0x7E).contains(&b) => Key::Char(b),
        b'\n' | b'\r' => Key::Char(b'\n'),
        _ => Key::Unknown,
    }
}

fn decode_extended(sc: u8) -> Key {
    match sc {
        0x48 => Key::Up,
        0x50 => Key::Down,
        _ => Key::Unknown,
    }
}

unsafe fn inb(port: u16) -> u8 {
    let v: u8;
    asm!("in al, dx", in("dx") port, out("al") v, options(nomem, nostack, preserves_flags));
    v
}
