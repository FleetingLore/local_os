//! 视口——canvas 上的竖直滚动窗口，换行由视口处理。

use crate::arch::vga as framebuffer;
use canvas::TextCanvas;
use font::{glyph_of, Glyph, WRAP_MARKER_COLOR};

pub const PIXEL_Y0: usize = 12;
pub const VISIBLE_ROWS: usize = 13;

pub struct Viewport {
    pub top_row: usize,
    pub char_h: usize,
    pub h_gap: usize,
    pub v_gap: usize,
    pub margin: usize,
}

impl Viewport {
    pub const fn new() -> Self {
        Self {
            top_row: 0,
            char_h: 12,
            h_gap: 1,
            v_gap: 0,
            margin: 16,
        }
    }

    pub fn text_width(&self) -> usize {
        framebuffer::SCREEN_WIDTH.saturating_sub(self.margin * 2)
    }

    pub fn total_height(&self) -> usize {
        VISIBLE_ROWS * self.char_h + (VISIBLE_ROWS - 1) * self.v_gap
    }

    fn row_y(&self, visible_row: usize) -> usize {
        PIXEL_Y0 + visible_row * (self.char_h + self.v_gap)
    }

    pub fn scroll_into_view(&mut self, cursor_row: usize) {
        self.top_row = cursor_row.saturating_sub(VISIBLE_ROWS - 1);
    }
    pub fn scroll_up(&mut self) {
        if self.top_row > 0 {
            self.top_row -= 1;
        }
    }
    pub fn scroll_down(&mut self, canvas: &TextCanvas) {
        if self.top_row + VISIBLE_ROWS <= canvas.row {
            self.top_row += 1;
        }
    }

    // ── 渲染 ────────────────────────────────────

    #[inline(never)]
    pub fn redraw_all(&self, canvas: &TextCanvas) {
        let mut vrow = 0usize;
        let mut crow = self.top_row;
        let mut ccol = 0usize;
        let mut continuation = false;

        while vrow < VISIBLE_ROWS {
            let pixel_y = self.row_y(vrow);
            for py in 0..self.char_h {
                framebuffer::draw_horizontal_line(0, pixel_y + py, framebuffer::SCREEN_WIDTH, 0x00);
            }

            let len = canvas.col_len(crow);
            if len == 0 && !continuation {
                vrow += 1;
                crow += 1;
                ccol = 0;
                continue;
            }

            if continuation {
                let g = glyph_of(font::RANGLE);
                let gx = self.margin.saturating_sub(g.width() + 4);
                self.draw_glyph(pixel_y, gx, &g, WRAP_MARKER_COLOR);
            }

            let tw = self.text_width();
            let mut px = self.margin;
            while ccol < len {
                let cell = canvas.get(ccol, crow);
                let fg = cell.fg;
                let g = glyph_of(cell.ch);
                if px + g.width() > self.margin + tw {
                    break;
                }
                self.draw_glyph(pixel_y, px, &g, fg);
                px += g.width() + self.h_gap;
                ccol += 1;
            }

            vrow += 1;
            if ccol >= len {
                crow += 1;
                ccol = 0;
                continuation = false;
            } else {
                continuation = true;
            }
        }
        framebuffer::flush_region(0, PIXEL_Y0, framebuffer::SCREEN_WIDTH, self.total_height());
    }

    pub fn redraw_row(&self, canvas: &TextCanvas, _: usize) {
        self.redraw_all(canvas);
    }

    #[allow(dead_code)]
    pub fn row_pixel_width(&self, canvas: &TextCanvas, row: usize) -> usize {
        let mut px = 0usize;
        for col in 0..canvas.col_len(row) {
            px += glyph_of(canvas.get(col, row).ch).width() + self.h_gap;
        }
        px
    }

    fn draw_glyph(&self, y: usize, x: usize, g: &Glyph, fg: u8) {
        for gy in 0..self.char_h {
            for gx in 0..g.width() {
                if g.pixel(gy, gx) {
                    framebuffer::write_pixel(x + gx, y + gy, fg);
                }
            }
        }
    }
}
