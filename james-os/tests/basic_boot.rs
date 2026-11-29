#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(james_os::test_runner)]
#![reexport_test_harness_main = "test_main"]
#![allow(clippy::missing_panics_doc)]

use core::panic::PanicInfo;
use james_os::kernel::{BootInfo, hlt_loop};
use james_os::limine::{BASE_REVISION, FRAMEBUFFER_REQUEST, HHDM_REQUEST, MEMORY_MAP_REQUEST};
use james_os::{kernel, println};
use x86_64::VirtAddr;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    james_os::test_panic_handler(info);
}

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

#[test_case]
fn test_println() {
    println!("test_println output");
}
