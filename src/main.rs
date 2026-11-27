#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(james_os::test_runner)]
#![reexport_test_harness_main = "test_main"]

use bootloader as _;
use james_os::kernel::hlt_loop;
use james_os::{kernel, println};

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    println!("Received a panic: {}", info);

    hlt_loop();
}

static JAMES_TSUNYOKU: &str = "JAMES TSUNYOKU\nMORE JAMES TSUNYOKU\nYET ANOTHER JAMES TSUNYOKU";

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    println!("{}", JAMES_TSUNYOKU);

    kernel::init();

    #[cfg(test)]
    test_main();

    hlt_loop();
}

#[cfg(test)]
mod tests {
    use core::panic::PanicInfo;
    use james_os::test_panic_handler;

    #[panic_handler]
    fn panic(info: &PanicInfo) -> ! {
        test_panic_handler(info);
    }

    #[test_case]
    fn basic_test() {
        assert_eq!(1, 1);
    }
}
