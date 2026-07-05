//! VGA 256 色调色板 + 16 组前景/背景颜色对。
//!
//! PALETTE：16 种 RGB 颜色（硬件 DAC）
//! PAIRS：  16 组 (前景, 背景) 索引（软件映射）

use core::arch::asm;

pub struct Rgb6 {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb6 {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

/// 硬件调色板（16 色 RGB）
pub const PALETTE: [Rgb6; 16] = [
    Rgb6::new(0, 0, 0),    // 0 黑
    Rgb6::new(0, 0, 42),   // 1 暗蓝
    Rgb6::new(0, 42, 0),   // 2 暗绿
    Rgb6::new(0, 42, 42),  // 3 暗青
    Rgb6::new(42, 0, 0),   // 4 暗红
    Rgb6::new(42, 0, 42),  // 5 暗品红
    Rgb6::new(42, 42, 0),  // 6 暗黄
    Rgb6::new(42, 42, 42), // 7 灰
    Rgb6::new(21, 21, 21), // 8 深灰
    Rgb6::new(21, 21, 63), // 9 亮蓝
    Rgb6::new(21, 63, 21), // A 亮绿
    Rgb6::new(21, 63, 63), // B 亮青
    Rgb6::new(63, 21, 21), // C 亮红
    Rgb6::new(63, 21, 63), // D 亮品红
    Rgb6::new(63, 63, 21), // E 亮黄
    Rgb6::new(63, 63, 63), // F 白
];

/// 将硬件调色板写入 VGA DAC
pub fn set_palette(pal: &[Rgb6; 16]) {
    unsafe {
        outb(0x3C8, 0);
        for c in pal {
            outb(0x3C9, c.r);
            outb(0x3C9, c.g);
            outb(0x3C9, c.b);
        }
    }
}

unsafe fn outb(port: u16, val: u8) {
    asm!("out dx, al", in("dx") port, in("al") val, options(nomem, nostack, preserves_flags));
}
