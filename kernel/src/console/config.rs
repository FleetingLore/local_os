//! 控制台布局配置——可切换的 UI 元素。
#![allow(dead_code)]

pub struct Layout {
    pub show_title: bool,
    pub show_status: bool,
    /// 视口是否占满剩余空间（title/status 隐藏时）
    pub viewport_fills: bool,
}

impl Layout {
    pub const fn new() -> Self {
        Self {
            show_title: true,
            show_status: true,
            viewport_fills: true,
        }
    }

    /// 标题区高度（0 = 隐藏）
    pub fn title_height(&self, char_h: usize) -> usize {
        if self.show_title {
            char_h
        } else {
            0
        }
    }

    /// 标题顶部 y
    pub fn title_y(&self) -> usize {
        if self.show_title {
            0
        } else {
            0
        }
    }

    /// 视口顶部 y
    pub fn viewport_y0(&self, char_h: usize) -> usize {
        self.title_height(char_h)
    }

    /// 底部预留高度（状态栏 + 分隔线）
    pub fn bottom_reserved(&self, char_h: usize) -> usize {
        if self.show_status {
            char_h * 2 + 2
        } else {
            0
        }
    }
}
