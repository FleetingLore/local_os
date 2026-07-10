//! 320×200 帧缓冲——双缓冲消除闪烁。
//!
//! 修改 PIXEL_SCALE 可放大像素（1=原生, 2=2×2, 3=3×3）。

/// 像素放大倍数（运行前设定）
pub const PIXEL_SCALE: usize = 1;

/// 逻辑分辨率（OS 看到的）
pub const SCREEN_WIDTH: usize = 320 / PIXEL_SCALE;
pub const SCREEN_HEIGHT: usize = 200 / PIXEL_SCALE;

/// 物理分辨率（实际显存）
const PHYSICAL_W: usize = 320;
const PHYSICAL_H: usize = 200;

/// 后台缓冲区（物理尺寸 320×200，64KB）
static mut BACK: [u8; PHYSICAL_W * PHYSICAL_H] = [0; PHYSICAL_W * PHYSICAL_H];
/// 显存地址
const VRAM: *mut u8 = 0xA0000 as *mut u8;

// ── 公开 API ───────────────────────────────────

/// 清屏（后台 + 显存）
pub fn clear_black() {
    unsafe {
        for i in 0..PHYSICAL_W * PHYSICAL_H {
            BACK[i] = 0;
        }
    }
    flush_all();
}

/// 写一个像素到后台（逻辑坐标，自动按 PIXEL_SCALE 放大）
pub fn write_pixel(x: usize, y: usize, color: u8) {
    let s = PIXEL_SCALE;
    for dy in 0..s {
        for dx in 0..s {
            let px = x * s + dx;
            let py = y * s + dy;
            if px < PHYSICAL_W && py < PHYSICAL_H {
                unsafe {
                    BACK[py * PHYSICAL_W + px] = color;
                }
            }
        }
    }
}

/// 读像素（从后台，逻辑坐标）
#[allow(dead_code)]
pub fn read_pixel(x: usize, y: usize) -> u8 {
    let px = x * PIXEL_SCALE;
    let py = y * PIXEL_SCALE;
    if px < PHYSICAL_W && py < PHYSICAL_H {
        unsafe { BACK[py * PHYSICAL_W + px] }
    } else {
        0
    }
}

/// 画水平线（逻辑坐标）
pub fn draw_horizontal_line(x: usize, y: usize, length: usize, color: u8) {
    for offset in 0..length {
        write_pixel(x + offset, y, color);
    }
}

/// 把整个后台推到显存
pub fn flush_all() {
    unsafe {
        for i in 0..PHYSICAL_W * PHYSICAL_H {
            VRAM.add(i).write_volatile(BACK[i]);
        }
    }
}

/// 只刷新指定像素区域（逻辑坐标，减少拷贝量）
pub fn flush_region(x: usize, y: usize, w: usize, h: usize) {
    let s = PIXEL_SCALE;
    let px0 = x * s;
    let py0 = y * s;
    let pw = w * s;
    let ph = h * s;
    for py in py0..(py0 + ph).min(PHYSICAL_H) {
        let row_off = py * PHYSICAL_W;
        for px in px0..(px0 + pw).min(PHYSICAL_W) {
            unsafe {
                VRAM.add(row_off + px).write_volatile(BACK[row_off + px]);
            }
        }
    }
}

// ── 旧 API（闲置） ────────────────────────────

#[allow(dead_code)]
pub fn draw_vertical_line(x: usize, y: usize, length: usize, color: u8) {
    for offset in 0..length {
        write_pixel(x, y + offset, color);
    }
}
