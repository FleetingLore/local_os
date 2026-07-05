//! x86_64 panic 显示——串口输出完整信息，屏幕状态栏显示摘要。

use core::fmt::Write;
use core::panic::PanicInfo;

use super::serial;
use crate::status::CONSOLE;

/// 平台特定的 panic 信息输出
pub fn display_panic(info: &PanicInfo) {
    // ── 串口：完整详细信息 ──────────────────────
    let mut sw = SerialWriter;
    let _ = writeln!(sw, "\n=== PANIC ===");
    if let Some(loc) = info.location() {
        let _ = writeln!(sw, "at {}:{}", loc.file(), loc.line());
    }
    let _ = writeln!(sw, "{}", info.message());
    let _ = writeln!(sw, "=============\n");

    // ── 屏幕：状态栏摘要 ────────────────────────
    let c = unsafe { &mut *core::ptr::addr_of_mut!(CONSOLE) };
    if let Some(loc) = info.location() {
        // 在状态栏拼一行：文件名:行号
        let file = loc.file();
        // 只取文件名最后一段（去掉路径前缀）
        let short = file.rsplit('/').next().unwrap_or(file);
        c.write_status_file_line(short, loc.line());
    } else {
        c.write_status("MRANIC", crate::console::STATUS_PANIC);
    }
}

/// 串口 writer，桥接 core::fmt 到 serial::puts
struct SerialWriter;
impl Write for SerialWriter {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        serial::puts(s);
        Ok(())
    }
}
