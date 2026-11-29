#![feature(abi_x86_interrupt)]
#![no_std]
#![no_main]
#![allow(clippy::missing_panics_doc)]

use core::hint::black_box;
use core::panic::PanicInfo;
use james_os::kernel::hlt_loop;
use james_os::limine::BASE_REVISION;
use james_os::qemu::{QemuExitCode, exit_qemu};
use james_os::{serial_print, serial_println};
use spin::LazyLock;
use x86_64::structures::idt::{InterruptDescriptorTable, InterruptStackFrame};

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    james_os::test_panic_handler(info);
}

static TEST_IDT: LazyLock<InterruptDescriptorTable> = LazyLock::new(|| {
    let mut idt = InterruptDescriptorTable::new();

    unsafe {
        idt.double_fault
            .set_handler_fn(test_double_fault_handler)
            .set_stack_index(james_os::gdt::DOUBLE_FAULT_IST_INDEX);
    }

    idt
});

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

pub extern "C" fn kernel_main() -> ! {
    assert!(BASE_REVISION.is_supported());

    serial_print!("stack_overflow::_start...\t");

    james_os::gdt::init();
    init_test_idt();

    stack_overflow();

    panic!("Execution continued beyond stack overflow");
}

#[allow(unconditional_recursion)]
fn stack_overflow() {
    black_box(stack_overflow());
}
