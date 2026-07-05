//! 系统状态 + panic 入口。
//!
//! 保持平台无关：只调用 `arch::panic::display_panic` 接口，
//! 具体如何展示由各架构自己实现。

use crate::console::Console;
use core::panic::PanicInfo;

/// 全局控制台实例——main 和 panic handler 共用
pub static mut CONSOLE: Console = Console::new();

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    crate::arch::panic::display_panic(info);
    loop {}
}
