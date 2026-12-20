#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(james_os::test_runner)]
#![reexport_test_harness_main = "test_main"]

extern crate alloc;

use james_os::boot::limine::{collect_limine_boot_info};
use james_os::tasks::Task;
use james_os::tasks::executor::Executor;
use james_os::{kernel, println, tasks};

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
    let boot_info = collect_limine_boot_info();

    kernel::init(boot_info);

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
