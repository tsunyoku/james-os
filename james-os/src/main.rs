#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(james_os::test_runner)]
#![reexport_test_harness_main = "test_main"]

extern crate alloc;

use bootloader as _;
use bootloader::{BootInfo, entry_point};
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

entry_point!(kernel_main);

fn kernel_main(boot_info: &'static BootInfo) -> ! {
    println!("{}", JAMES_TSUNYOKU);

    kernel::init(boot_info);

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
