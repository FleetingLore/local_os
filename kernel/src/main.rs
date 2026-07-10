#![no_std]
#![no_main]

mod arch;
mod console;
mod mem;
mod root;
mod runtime;
mod status;
mod tools;

#[unsafe(no_mangle)]
pub extern "C" fn _start(_: &bootloader::BootInfo) -> ! {
    // ── 初始化 bump allocator ──
    unsafe {
        mem::init(0x0050_0000, 0x00B0_0000);
    } // 5MB起，可用约11MB
    let console = status::console_mut();
    arch::color::set_palette(&arch::color::PALETTE);
    console.init();

    // console.write_str("0123456789\n");
    // console.write_str("abcdefghijklmnopqrstuvwxyz\n");
    // console.write_str("ALER UBNC TDPQ IHOX FGJK MSVWYZ\n");
    // console.write_str(":.'|#+-=<>[]\n\n");
    // console.write_str(
    //     "this is a very long line that should wrap around and show a gray continuation marker.\n\n",
    // );
    // for i in 1..=10 {
    //     console.write_str("line ");
    //     if i >= 10 {
    //         console.write_char(b'0' + (i / 10) as u8);
    //     }
    //     console.write_char(b'0' + (i % 10) as u8);
    //     console.write_char(b'\n');
    // }

    console.write_str("ready.\n");
    console.show_prompt();

    loop {
        if let Some(key) = arch::keyboard::try_read() {
            console.handle_key(key);
        }
    }
}
