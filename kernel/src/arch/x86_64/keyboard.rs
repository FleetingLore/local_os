//! PS/2 键盘驱动——轮询读 scancode，翻译为 Key 事件。
//!
//! QEMU 默认通过 8042 控制器将 Set 2 扫描码转译为 Set 1，
//! 本驱动按 Set 1 查表解码。仅输出 font 中已定义的字符。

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

/// 扫描码 → Key 映射表（128 槽）
static MAP: [Option<Key>; 128] = {
    let mut m = [None; 128];
    // 数字行
    m[0x02] = Some(Key::Char(b'1'));
    m[0x03] = Some(Key::Char(b'2'));
    m[0x04] = Some(Key::Char(b'3'));
    m[0x05] = Some(Key::Char(b'4'));
    m[0x06] = Some(Key::Char(b'5'));
    m[0x07] = Some(Key::Char(b'6'));
    m[0x08] = Some(Key::Char(b'7'));
    m[0x09] = Some(Key::Char(b'8'));
    m[0x0A] = Some(Key::Char(b'9'));
    m[0x0B] = Some(Key::Char(b'0'));
    m[0x0C] = Some(Key::Char(b'-'));
    m[0x0D] = Some(Key::Char(b'='));
    m[0x0E] = Some(Key::Char(0x08)); // Backspace
                                     // Tab / QWERTY 行
    m[0x0F] = Some(Key::Char(b'\t'));
    m[0x10] = Some(Key::Char(b'q'));
    m[0x11] = Some(Key::Char(b'w'));
    m[0x12] = Some(Key::Char(b'e'));
    m[0x13] = Some(Key::Char(b'r'));
    m[0x14] = Some(Key::Char(b't'));
    m[0x15] = Some(Key::Char(b'y'));
    m[0x16] = Some(Key::Char(b'u'));
    m[0x17] = Some(Key::Char(b'i'));
    m[0x18] = Some(Key::Char(b'o'));
    m[0x19] = Some(Key::Char(b'p'));
    m[0x1A] = Some(Key::Char(b'['));
    m[0x1B] = Some(Key::Char(b']'));
    m[0x1C] = Some(Key::Char(b'\n')); // Enter
                                      // ASDF 行
    m[0x1E] = Some(Key::Char(b'a'));
    m[0x1F] = Some(Key::Char(b's'));
    m[0x20] = Some(Key::Char(b'd'));
    m[0x21] = Some(Key::Char(b'f'));
    m[0x22] = Some(Key::Char(b'g'));
    m[0x23] = Some(Key::Char(b'h'));
    m[0x24] = Some(Key::Char(b'j'));
    m[0x25] = Some(Key::Char(b'k'));
    m[0x26] = Some(Key::Char(b'l'));
    m[0x27] = Some(Key::Char(b';'));
    m[0x28] = Some(Key::Char(b'\''));
    m[0x2B] = Some(Key::Char(b'\\'));
    // ZXCV 行
    m[0x2C] = Some(Key::Char(b'z'));
    m[0x2D] = Some(Key::Char(b'x'));
    m[0x2E] = Some(Key::Char(b'c'));
    m[0x2F] = Some(Key::Char(b'v'));
    m[0x30] = Some(Key::Char(b'b'));
    m[0x31] = Some(Key::Char(b'n'));
    m[0x32] = Some(Key::Char(b'm'));
    m[0x33] = Some(Key::Char(b','));
    m[0x34] = Some(Key::Char(b'.'));
    m[0x35] = None;
    // 空格
    m[0x39] = Some(Key::Char(b' '));
    // 功能键
    m[0x3B] = Some(Key::F1);
    m[0x3C] = Some(Key::F2);
    m[0x3D] = Some(Key::F3);
    m
};

static mut SHIFT: bool = false;

/// Shift 转换表：按键 ASCII → 上档 ASCII
static SHIFT_MAP: [Option<u8>; 128] = {
    let mut m = [None; 128];
    m[b',' as usize] = Some(b'<');
    m[b'.' as usize] = Some(b'>');
    m[b'=' as usize] = Some(b'+');
    m[b';' as usize] = Some(b':');
    m[b'\\' as usize] = Some(b'|');
    m
};

/// 非阻塞读键；无键可读时返回 None
pub fn try_read() -> Option<Key> {
    if !data_ready() {
        return None;
    }
    let sc = unsafe { inb(PS2_DATA) };

    // 扩展前缀 → 方向键等
    if sc == 0xE0 {
        while !data_ready() {}
        let sc2 = unsafe { inb(PS2_DATA) };
        return Some(decode_extended(sc2));
    }

    // 上档键
    if sc == 0x2A || sc == 0x36 {
        unsafe {
            SHIFT = true;
        }
        return Some(Key::Unknown);
    }
    if sc == 0xAA || sc == 0xB6 {
        unsafe {
            SHIFT = false;
        }
        return Some(Key::Unknown);
    }

    // 忽略释放码（bit7 = 1）
    if sc & 0x80 != 0 {
        return Some(Key::Unknown);
    }

    let key = MAP[sc as usize].unwrap_or(Key::Unknown);
    // 上档转换
    if unsafe { SHIFT } {
        if let Key::Char(c) = key {
            // 先查 SHIFT_MAP（标点符号）
            if let Some(shifted) = SHIFT_MAP[c as usize] {
                return Some(Key::Char(shifted));
            }
            // 再处理字母
            if let b'a'..=b'z' = c {
                return Some(Key::Char(c - 32));
            }
        }
    }
    Some(key)
}

// ── 内部 ────────────────────────────────────────

fn data_ready() -> bool {
    unsafe { inb(PS2_STATUS) & 1 != 0 }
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
