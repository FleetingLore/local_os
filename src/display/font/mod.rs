//! 256 字符系统——u8 索引, 宽度自动检测, 向下补零。
#![allow(non_upper_case_globals, dead_code)]

pub mod glyphs;
pub use glyphs::*;

// ── 字符类型 ────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Char(pub u8);

impl Char {
    pub const fn from_ascii(byte: u8) -> Option<Self> {
        if (byte as usize) < 128 {
            glyphs::ASCII_MAP[byte as usize]
        } else {
            None
        }
    }

    pub fn default_fg(self) -> u8 {
        glyphs::FG_TABLE[self.0 as usize]
    }
}

pub const WRAP_MARKER_COLOR: u8 = 0x08;

// ── Glyph / CharCell ────────────────────────────

// ── Glyph / CharCell ────────────────────────────

#[derive(Clone, Copy)]
pub struct Glyph(pub u64);
impl Glyph {
    pub const fn new(bits: u64, width: u8) -> Self {
        let w = if width > 7 {
            7
        } else if width < 1 {
            1
        } else {
            width
        };
        Self(bits | (((w as u64 - 1) & 0x7) << 60))
    }
    pub fn pixel(&self, row: usize, col: usize) -> bool {
        (self.0 >> (row * 5 + col)) & 1 != 0
    }
    pub fn width(&self) -> usize {
        (((self.0 >> 60) & 0x7) + 1) as usize
    }
}

#[derive(Clone, Copy)]
pub struct CharCell(pub u64);
impl CharCell {
    pub const BLANK: Self = Self(0);
    pub const fn from_glyph(glyph: Glyph) -> Self {
        Self(glyph.0)
    }
    pub fn pixel(&self, row: usize, col: usize) -> bool {
        (self.0 >> (row * 5 + col)) & 1 != 0
    }
    pub fn width(&self) -> usize {
        (((self.0 >> 60) & 0x7) + 1) as usize
    }
}

// ── 字形宏（自动算宽度，只写内容行，向下补零） ──

#[macro_export]
macro_rules! glyph {
    // 带 skip
    ($w:literal, skip=$n:literal; $($row:literal),+ $(,)?) => {{
        let mut result: u64 = 0;
        let mut ri = $n as u64;
        $(
            let bytes = $row.as_bytes();
            let mut rv: u64 = 0; let mut ci = 0;
            while ci < 5 && ci < bytes.len() {
                if bytes[ci] == b'#' { rv |= 1 << ci; }
                ci += 1;
            }
            result |= rv << (ri * 5); ri += 1;
        )+
        let _ = ri;
        $crate::display::font::Glyph::new(result, $w)
    }};
    // 无 skip
    ($($row:literal),+ $(,)?) => {{
        let mut result: u64 = 0;
        let mut max_w: u64 = 0;
        let mut ri = 0u64;
        $( let bytes = $row.as_bytes();
           let mut rv: u64 = 0; let mut ci = 0;
           while ci < 5 && ci < bytes.len() {
               if bytes[ci] == b'#' {
                   rv |= 1 << ci;
                   let w = (ci as u64) + 1;
                   if w > max_w { max_w = w; }
               }
               ci += 1;
           }
           result |= rv << (ri * 5); ri += 1;
        )+
        let _ = ri;
        $crate::display::font::Glyph::new(result, max_w as u8)
    }};
}

#[macro_export]
macro_rules! colored {
    ($glyph:expr, $color:expr) => {{
        let g: $crate::display::font::Glyph = $glyph;
        $crate::display::font::CharCell(
            (g.0 & 0x0FFF_FFFF_FFFF_FFFF) | ((($color as u64) & 0xF) << 60),
        )
    }};
}

// ── 字形表 ──────────────────────────────────────

pub fn glyph_of(ch: Char) -> Glyph {
    glyphs::GLYPH_TABLE[ch.0 as usize]
}
