#![no_std]
#![feature(abi_x86_interrupt)]
#![cfg_attr(test, no_main)]
#![feature(custom_test_frameworks)]
#![test_runner(crate::test_runner)]
#![reexport_test_harness_main = "test_main"]

extern crate alloc;

pub mod allocator;
pub mod boot;
pub mod gdt;
pub mod graphics;
pub mod interrupts;
pub mod kernel;
pub mod memory;
pub mod qemu;
pub mod serial;
pub mod tasks;
pub mod utils;

use crate::kernel::hlt_loop;
use crate::qemu::{QemuExitCode, exit_qemu};
use core::panic::PanicInfo;

#[cfg(test)]
use crate::boot::limine::collect_limine_boot_info;

#[cfg(test)]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    test_panic_handler(info);
}

/// # Panics
/// May panic if it fails to get the required information from limine
#[cfg(test)]
pub extern "C" fn kernel_main() -> ! {
    let boot_info = collect_limine_boot_info();

    kernel::init(boot_info);

    test_main();

    hlt_loop();
}

pub fn test_panic_handler(info: &PanicInfo) -> ! {
    serial_println!("[fail] err: {}", info);
    exit_qemu(QemuExitCode::Failed);
    hlt_loop();
}

pub fn test_runner(tests: &[&dyn TestUnit]) {
    serial_println!("Running {} tests", tests.len());

    for test in tests {
        test.run();
    }

    exit_qemu(QemuExitCode::Success);
}

pub trait TestUnit {
    fn run(&self) -> ();
}

impl<T> TestUnit for T
where
    T: Fn(),
{
    fn run(&self) {
        serial_print!("{}...\t", core::any::type_name::<T>());
        self();
        serial_println!("[ok]");
    }
}
