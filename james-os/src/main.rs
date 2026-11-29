#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(james_os::test_runner)]
#![reexport_test_harness_main = "test_main"]

extern crate alloc;

use james_os::kernel::BootInfo;
use james_os::limine::{BASE_REVISION, FRAMEBUFFER_REQUEST, HHDM_REQUEST, MEMORY_MAP_REQUEST};
use james_os::tasks::Task;
use james_os::tasks::executor::Executor;
use james_os::{kernel, println, tasks};
use x86_64::VirtAddr;

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    println!("Received a panic: {}", info);

    kernel::hlt_loop();
}

static JAMES_TSUNYOKU: &str = "JAMES TSUNYOKU\nMORE JAMES TSUNYOKU\nYET ANOTHER JAMES TSUNYOKU";

/// # Panics
/// May panic if it fails to get the required information from limine
#[unsafe(no_mangle)]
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

    println!("{}", JAMES_TSUNYOKU);

    #[cfg(test)]
    test_main();

    let mut executor = Executor::new();
    executor.spawn(Task::new(tasks::keyboard::handle_key_presses()));
    executor.run();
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
    #[allow(clippy::eq_op)]
    fn basic_test() {
        assert_eq!(1, 1);
    }
}
