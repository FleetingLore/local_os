//! 运行时——给工具提供安全的系统服务访问。
//!
//! 所有工具通过这里拿控制台、内存、根节点等，
//! 不直接碰 `unsafe` static。

use crate::console::Console;
use crate::root::RootDir;

/// 获取全局控制台的可变引用
pub fn console() -> &'static mut Console {
    crate::status::console_mut()
}

/// 获取文件系统根节点
pub fn root() -> &'static RootDir {
    &crate::root::ROOT
}
