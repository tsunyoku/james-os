#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(crate::tests::test_runner)]
#![reexport_test_harness_main = "test_main"]

mod vga;
mod qemu;
mod serial;

use core::panic::PanicInfo;

#[cfg(not(test))]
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
mod tests {
    use core::panic::PanicInfo;
    use crate::qemu::{exit_qemu, QemuExitCode};
    use crate::{serial_print, serial_println};

    #[cfg(test)]
    #[panic_handler]
    fn panic(info: &PanicInfo) -> ! {
        serial_println!("[fail] err: {}", info);
        exit_qemu(QemuExitCode::Failed);
        loop {}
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

    #[cfg(test)]
    pub fn test_runner(tests: &[&dyn TestUnit]) {
        serial_println!("Running {} tests", tests.len());

        for test in tests {
            test.run();
        }

        exit_qemu(QemuExitCode::Success);
    }

    #[test_case]
    fn basic_test() {
        assert_eq!(1, 1);
    }
}