#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(james_os::test_runner)]
#![reexport_test_harness_main = "test_main"]

use core::panic::PanicInfo;
use james_os::kernel::hlt_loop;
use james_os::println;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    james_os::test_panic_handler(info);
}

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    test_main();

    hlt_loop();
}

#[test_case]
fn test_println() {
    println!("test_println output");
}
