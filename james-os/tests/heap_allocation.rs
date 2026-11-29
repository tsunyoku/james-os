#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(james_os::test_runner)]
#![reexport_test_harness_main = "test_main"]
#![allow(clippy::missing_panics_doc)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::panic::PanicInfo;
use james_os::allocator::HEAP_SIZE;
use james_os::kernel;
use james_os::kernel::{BootInfo, hlt_loop};
use james_os::limine::{BASE_REVISION, FRAMEBUFFER_REQUEST, HHDM_REQUEST, MEMORY_MAP_REQUEST};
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
fn one_box() {
    let heap_value_1 = Box::new(727);
    let heap_value_2 = Box::new(69);

    assert_eq!(*heap_value_1, 727);
    assert_eq!(*heap_value_2, 69);
}

#[test_case]
fn many_boxes() {
    for i in 0..HEAP_SIZE {
        let x = Box::new(i);
        assert_eq!(*x, i);
    }
}

#[test_case]
fn large_vec() {
    let n = 1000;

    let mut vec = Vec::new();

    for i in 0..n {
        vec.push(i);
    }

    assert_eq!(vec.iter().sum::<u64>(), (n - 1) * n / 2);
}
