#![no_std]
#![feature(abi_x86_interrupt)]
#![cfg_attr(test, no_main)]
#![feature(custom_test_frameworks)]
#![test_runner(crate::test_runner)]
#![reexport_test_harness_main = "test_main"]

extern crate alloc;

pub mod allocator;
pub mod gdt;
pub mod graphics;
pub mod interrupts;
pub mod kernel;
pub mod limine;
pub mod memory;
pub mod qemu;
pub mod serial;
pub mod tasks;
pub mod utils;

use crate::kernel::hlt_loop;

#[cfg(test)]
use crate::kernel::BootInfo;

use crate::qemu::{QemuExitCode, exit_qemu};

use core::panic::PanicInfo;

#[cfg(test)]
use crate::limine::{BASE_REVISION, FRAMEBUFFER_REQUEST, HHDM_REQUEST, MEMORY_MAP_REQUEST};

#[cfg(test)]
use x86_64::VirtAddr;

#[cfg(test)]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    test_panic_handler(info);
}

/// # Panics
/// May panic if it fails to get the required information from limine
#[cfg(test)]
pub extern "C" fn kernel_main() -> ! {
    assert!(BASE_REVISION.is_supported());

    let memory_map = MEMORY_MAP_REQUEST
        .response()
        .expect("failed to get memory map from limine");

    let physical_memory_offset = VirtAddr::new(
        HHDM_REQUEST
            .response()
            .expect("failed to get higher half from limine")
            .offset,
    );

    let frame_buffer = FRAMEBUFFER_REQUEST
        .response()
        .expect("failed to get frame buffer from limine");

    kernel::init(&BootInfo {
        memory_map,
        physical_memory_offset,
        frame_buffer,
    });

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
