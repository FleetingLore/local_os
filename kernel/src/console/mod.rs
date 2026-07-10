//! 控制台——标题行 + 视口 + 状态栏 + 键盘输入。
//!
//! 字符高度、间距从 viewport 读取，统一控制。

pub mod config;
pub mod viewport;

use crate::arch::vga as framebuffer;
use canvas::TextCanvas;
use config::Layout;
use font::{glyph_of, Char, Glyph};
use viewport::Viewport;

const TITLE_Y: usize = 0;
const SEP_COLOR: u8 = 0x0F;

/// 状态颜色
pub const STATUS_OK: u8 = 0x09;
pub const STATUS_PANIC: u8 = 0x0C;

pub struct Console {
    canvas: TextCanvas,
    viewport: Viewport,
    pub layout: Layout,
    /// 终端输入缓冲
    input_buf: [u8; 128],
    input_pos: usize,
}

impl Console {
    pub const fn new() -> Self {
        Self {
            canvas: TextCanvas::new(),
            viewport: Viewport::new(),
            layout: Layout::new(),
            input_buf: [0; 128],
            input_pos: 0,
        }
    }

    // ── 布局计算 ────────────────────────────────

    fn sep_y(&self) -> usize {
        if !self.layout.show_status {
            return framebuffer::SCREEN_HEIGHT; // 不画
        }
        framebuffer::SCREEN_HEIGHT.saturating_sub(self.viewport.char_h * 2 + 2)
    }

    fn status_y(&self) -> usize {
        self.sep_y() + 4
    }

    /// 重新布局（char_h / v_gap 等参数变化后调用）
    #[allow(dead_code)]
    pub fn relayout(&mut self) {
        self.viewport.scroll_into_view(self.canvas.row);
        self.viewport.redraw_all(&self.canvas);
        self.draw_separator();
    }

    /// 全屏重绘（toggle 标题/状态栏后）
    fn full_redraw(&mut self) {
        framebuffer::clear_black();
        if self.layout.show_title {
            self.write_title("LocalOS v0.1");
        }
        self.viewport.scroll_into_view(self.canvas.row);
        self.viewport.redraw_all(&self.canvas);
        if self.layout.show_status {
            self.write_status("ok", STATUS_OK);
        }
    }

    // ── 初始化 ──────────────────────────────────

    pub fn init(&mut self) {
        framebuffer::clear_black();
        self.draw_separator();
        self.write_title("LocalOS v0.1");
        self.write_status("ok", STATUS_OK);
    }

    // ── 标题 ────────────────────────────────────

    pub fn write_title(&mut self, text: &str) {
        let h = self.viewport.char_h;
        for py in TITLE_Y..TITLE_Y + h {
            framebuffer::draw_horizontal_line(0, py, framebuffer::SCREEN_WIDTH, 0x00);
        }
        // 计算标题像素宽度，在文本区内居中
        let text_w = text_width(text, self.viewport.h_gap);
        let tw = self.viewport.text_width();
        let mut px = self.viewport.margin + (tw.saturating_sub(text_w)) / 2;
        for byte in text.bytes() {
            if let Some(ch) = Char::from_ascii(byte) {
                let g = glyph_of(ch);
                self.draw_glyph(TITLE_Y, px, &g, 0x0F);
                px += g.width() + self.viewport.h_gap;
            }
        }
        framebuffer::flush_region(0, TITLE_Y, framebuffer::SCREEN_WIDTH, h);
    }

    // ── 状态栏 ──────────────────────────────────

    pub fn write_status(&mut self, msg: &str, color: u8) {
        let sy = self.status_y();
        let sep = self.sep_y();
        for py in sy..framebuffer::SCREEN_HEIGHT {
            framebuffer::draw_horizontal_line(0, py, framebuffer::SCREEN_WIDTH, 0x00);
        }
        self.draw_separator();
        let mut px = self.viewport.margin;
        for byte in msg.bytes() {
            if let Some(ch) = Char::from_ascii(byte) {
                let g = glyph_of(ch);
                if px + g.width() <= framebuffer::SCREEN_WIDTH {
                    self.draw_glyph(sy, px, &g, color);
                    px += g.width() + self.viewport.h_gap;
                }
            }
        }
        let h = framebuffer::SCREEN_HEIGHT - sep;
        framebuffer::flush_region(0, sep, framebuffer::SCREEN_WIDTH, h);
    }

    pub fn write_status_file_line(&mut self, file: &str, line: u32) {
        use core::fmt::Write;
        let mut buf = [0u8; 64];
        let pos = {
            let mut w = BufWriter {
                buf: &mut buf,
                pos: 0,
            };
            let _ = write!(w, "{}:{}", file, line);
            w.pos
        };
        let msg = core::str::from_utf8(&buf[..pos]).unwrap_or("PANIC");
        self.write_status(msg, STATUS_PANIC);
    }

    // ── 键盘 ────────────────────────────────────

    pub fn handle_key(&mut self, key: crate::arch::keyboard::Key) {
        match key {
            crate::arch::keyboard::Key::Up => {
                self.viewport.scroll_up();
                self.viewport.redraw_all(&self.canvas);
            }
            crate::arch::keyboard::Key::Down => {
                self.viewport.scroll_down(&self.canvas);
                self.viewport.redraw_all(&self.canvas);
            }
            crate::arch::keyboard::Key::F1 => {
                self.layout.show_title = !self.layout.show_title;
                self.full_redraw();
            }
            crate::arch::keyboard::Key::F2 => {
                self.layout.show_status = !self.layout.show_status;
                self.full_redraw();
            }
            // Enter —— 执行命令
            crate::arch::keyboard::Key::Char(b'\n') => {
                self.execute_command();
                self.show_prompt();
            }
            // 可打印字符 —— 回显 + 追加缓冲
            crate::arch::keyboard::Key::Char(b) if b == 0x08 => {
                // Backspace
                if self.input_pos > 0 {
                    self.input_pos -= 1;
                    // 在 canvas 上回退一格并擦除
                    if self.canvas.col > 0 {
                        self.canvas.col -= 1;
                    }
                    self.canvas.put(font::SPACE, 0x0F);
                    self.canvas.col = self.canvas.col.saturating_sub(1);
                    self.viewport.redraw_all(&self.canvas);
                }
            }
            crate::arch::keyboard::Key::Char(b) => {
                if self.input_pos < self.input_buf.len() {
                    self.input_buf[self.input_pos] = b;
                    self.input_pos += 1;
                }
                self.write_char(b);
            }
            _ => {}
        }
    }

    // ── 终端命令 ────────────────────────────────

    #[inline(never)]
    fn execute_command(&mut self) {
        self.write_char(b'\n');

        let len = self.input_pos;
        let mut cmd_buf = [0u8; 128];
        cmd_buf[..len].copy_from_slice(&self.input_buf[..len]);
        self.input_pos = 0;

        let cmd = core::str::from_utf8(&cmd_buf[..len]).unwrap_or("");
        let cmd = cmd.trim();

        if cmd.is_empty() {
            return;
        }

        // 输出收集器——避免 node.run() 里再拿一个 &mut Console
        let mut out_buf = [0u8; 512];
        let mut out_len = 0usize;
        {
            let out_buf_ptr = &raw mut out_buf as *mut [u8; 512];
            let out_len_ptr = &raw mut out_len as *mut usize;
            if let Some(node) = fs::resolve(crate::runtime::root(), cmd) {
                node.run(
                    &mut |s: &str| unsafe {
                        let buf = &mut *out_buf_ptr;
                        let len = &mut *out_len_ptr;
                        let bytes = s.as_bytes();
                        let end = (*len + bytes.len()).min(buf.len());
                        let n = end - *len;
                        buf[*len..end].copy_from_slice(&bytes[..n]);
                        *len = end;
                    },
                    &[],
                );
            } else {
                self.write_char(b'-');
                self.write_char(b' ');
                self.write_str(cmd);
                self.write_char(b'\n');
                return;
            }
        }
        // 统一写入
        if out_len > 0 {
            let out = core::str::from_utf8(&out_buf[..out_len]).unwrap_or("");
            self.write_str(out);
        }
    }

    pub fn show_prompt(&mut self) {
        self.write_str("> ");
    }

    // ── 文本输出 ────────────────────────────────

    #[inline(never)]
    pub fn write_char(&mut self, byte: u8) {
        if byte == b'\n' {
            self.canvas.newline();
            self.viewport.scroll_into_view(self.canvas.row);
            self.viewport.redraw_all(&self.canvas);
            return;
        }
        let Some(ch) = Char::from_ascii(byte) else {
            return;
        };

        self.canvas.put(ch, ch.default_fg());
        self.viewport.redraw_row(&self.canvas, self.canvas.row);
    }

    pub fn write_str(&mut self, s: &str) {
        for byte in s.bytes() {
            self.write_char(byte);
        }
    }

    // ── 辅助 ────────────────────────────────────

    fn draw_separator(&self) {
        let sy = self.sep_y();
        let m = self.viewport.margin.saturating_sub(6);
        let w = framebuffer::SCREEN_WIDTH.saturating_sub(m * 2);
        framebuffer::draw_horizontal_line(m, sy, w, SEP_COLOR);
    }

    fn draw_glyph(&self, y: usize, x: usize, g: &Glyph, fg: u8) {
        for gy in 0..self.viewport.char_h {
            for gx in 0..g.width() {
                if g.pixel(gy, gx) {
                    framebuffer::write_pixel(x + gx, y + gy, fg);
                }
            }
        }
    }
}

/// 计算 ASCII 字符串的像素宽度
fn text_width(s: &str, h_gap: usize) -> usize {
    let mut w = 0usize;
    for byte in s.bytes() {
        if let Some(ch) = Char::from_ascii(byte) {
            w += glyph_of(ch).width() + h_gap;
        }
    }
    w.saturating_sub(h_gap) // 最后一个字符不需要 gap
}

struct BufWriter<'a> {
    buf: &'a mut [u8],
    pos: usize,
}
impl core::fmt::Write for BufWriter<'_> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let bytes = s.as_bytes();
        let end = (self.pos + bytes.len()).min(self.buf.len());
        let n = end - self.pos;
        self.buf[self.pos..end].copy_from_slice(&bytes[..n]);
        self.pos = end;
        Ok(())
    }
}
