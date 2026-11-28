#![feature(abi_x86_interrupt)]
#![no_std]
#![no_main]

use bootloader::{BootInfo, entry_point};
use core::panic::PanicInfo;
use james_os::kernel::hlt_loop;
use james_os::qemu::{QemuExitCode, exit_qemu};
use james_os::{serial_print, serial_println};
use lazy_static::lazy_static;
use volatile::Volatile;
use x86_64::structures::idt::{InterruptDescriptorTable, InterruptStackFrame};

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    james_os::test_panic_handler(info);
}

lazy_static! {
    static ref TEST_IDT: InterruptDescriptorTable = {
        let mut idt = InterruptDescriptorTable::new();

        unsafe {
            idt.double_fault
                .set_handler_fn(test_double_fault_handler)
                .set_stack_index(james_os::gdt::DOUBLE_FAULT_IST_INDEX as u16);
        }

        idt
    };
}

extern "x86-interrupt" fn test_double_fault_handler(
    _stack_frame: InterruptStackFrame,
    _error_code: u64,
) -> ! {
    serial_println!("[ok]");
    exit_qemu(QemuExitCode::Success);
    hlt_loop();
}

fn init_test_idt() {
    TEST_IDT.load();
}

entry_point!(test_kernel_main);

fn test_kernel_main(_boot_info: &'static BootInfo) -> ! {
    serial_print!("stack_overflow::_start...\t");

    james_os::gdt::init();
    init_test_idt();

    stack_overflow();

    panic!("Execution continued beyond stack overflow");
}

#[allow(unconditional_recursion)]
fn stack_overflow() {
    stack_overflow();

    // required to prevent tail-call optimisation
    Volatile::new(0).read();
}
