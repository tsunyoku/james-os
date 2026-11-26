#![no_std]
#![no_main]

pub mod vga;

use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    println!("Received a panic: {}", _info);

    loop {}
}

static JAMES_TSUNYOKU: &str = "JAMES TSUNYOKU\nMORE JAMES TSUNYOKU\nYET ANOTHER JAMES TSUNYOKU";

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    println!("{}", JAMES_TSUNYOKU);

    loop {}
}
