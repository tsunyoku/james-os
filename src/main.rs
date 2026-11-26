#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(crate::test_runner)]
#![reexport_test_harness_main = "test_main"]

mod vga;
mod qemu;

use core::panic::PanicInfo;
use crate::qemu::{exit_qemu, QemuExitCode};

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    println!("Received a panic: {}", _info);

    loop {}
}

static JAMES_TSUNYOKU: &str = "JAMES TSUNYOKU\nMORE JAMES TSUNYOKU\nYET ANOTHER JAMES TSUNYOKU";

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    println!("{}", JAMES_TSUNYOKU);

    #[cfg(test)]
    test_main();

    loop {}
}

#[cfg(test)]
pub fn test_runner(tests: &[&dyn Fn()]) {
    println!("Running {} tests", tests.len());

    for test in tests {
        test();
    }

    exit_qemu(QemuExitCode::Success);
}

#[test_case]
fn basic_test() {
    assert_eq!(1, 1);
    println!("basic test successful");
}