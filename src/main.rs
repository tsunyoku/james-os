#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(james_os::test_runner)]
#![reexport_test_harness_main = "test_main"]

use bootloader as _;
use bootloader::{BootInfo, entry_point};
use james_os::kernel::hlt_loop;
use james_os::{kernel, memory, println};
use x86_64::VirtAddr;

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    println!("Received a panic: {}", info);

    hlt_loop();
}

static JAMES_TSUNYOKU: &str = "JAMES TSUNYOKU\nMORE JAMES TSUNYOKU\nYET ANOTHER JAMES TSUNYOKU";

entry_point!(kernel_main);

fn kernel_main(boot_info: &'static BootInfo) -> ! {
    println!("{}", JAMES_TSUNYOKU);

    kernel::init();

    let physical_memory_offset = VirtAddr::new(boot_info.physical_memory_offset);
    let mut _mapper = unsafe { memory::init(physical_memory_offset) };
    let mut _frame_allocator =
        unsafe { memory::BootInfoFrameAllocator::new(&boot_info.memory_map) };

    #[cfg(test)]
    test_main();

    hlt_loop();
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
    fn basic_test() {
        assert_eq!(1, 1);
    }
}
