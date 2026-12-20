#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(james_os::test_runner)]
#![reexport_test_harness_main = "test_main"]
#![allow(clippy::missing_panics_doc)]

use core::panic::PanicInfo;
use james_os::kernel::hlt_loop;
use james_os::{kernel, println};
use james_os::boot::limine::collect_limine_boot_info;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    james_os::test_panic_handler(info);
}

pub extern "C" fn kernel_main() -> ! {
    let boot_info = collect_limine_boot_info();

    kernel::init(boot_info);

    test_main();

    hlt_loop();
}

#[test_case]
fn test_println() {
    println!("test_println output");
}
