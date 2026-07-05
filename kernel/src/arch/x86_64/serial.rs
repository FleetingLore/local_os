//! 串口调试输出——写 COM1 (0x3F8)，QEMU `-serial stdio` 会把输出打到终端。

#![allow(dead_code)]

const COM1: u16 = 0x3F8;

/// 写一个字节到串口
pub fn putc(c: u8) {
    unsafe {
        while (port_in(COM1 + 5) & 0x20) == 0 {} // 等发送寄存器空
        port_out(COM1, c);
    }
}

/// 写字符串
pub fn puts(s: &str) {
    for b in s.bytes() {
        putc(b);
    }
}

unsafe fn port_out(port: u16, value: u8) {
    core::arch::asm!("out dx, al", in("dx") port, in("al") value, options(nomem, nostack, preserves_flags));
}

unsafe fn port_in(port: u16) -> u8 {
    let v: u8;
    core::arch::asm!("in al, dx", in("dx") port, out("al") v, options(nomem, nostack, preserves_flags));
    v
}
