#![no_std]
#![no_main]

mod arch;
mod canvas;
mod console;
mod display;
mod status;

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    let console = unsafe { &mut *core::ptr::addr_of_mut!(status::CONSOLE) };
    arch::color::set_palette(&arch::color::PALETTE);
    console.init();

    console.write_str("0123456789\n");
    console.write_str("abcdefghijklmnopqrstuvwxyz\n");
    console.write_str("ALER UBNC TDPQ IHOX FGJK MSVWYZ\n");
    console.write_str(":.'|#+-=<>[]\n\n");
    console.write_str(
        "this is a very long line that should wrap around and show a gray continuation marker.\n\n",
    );
    console.write_str(
        "THICB ICB A SUERSX LONMB LINE THAT CBHOULME MURAMR AROUNME ANME CBHOMU A MBRASX CONTINUATION MNARSIER.\n\n",
    );
    for i in 1..=10 {
        console.write_str("line ");
        if i >= 10 {
            console.write_char(b'0' + (i / 10) as u8);
        }
        console.write_char(b'0' + (i % 10) as u8);
        console.write_char(b'\n');
    }

    loop {
        if let Some(key) = arch::keyboard::try_read() {
            console.handle_key(key);
        }
    }
}
