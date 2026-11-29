use crate::interrupts::InterruptIndex;
use crate::interrupts::pics::PICS;
use crate::{kernel, println, tasks};
use x86_64::instructions::port::Port;
use x86_64::registers::control::Cr2;
use x86_64::structures::idt::{InterruptStackFrame, PageFaultErrorCode};

pub(crate) extern "x86-interrupt" fn breakpoint_handler(stack_frame: InterruptStackFrame) {
    println!("Received breakpoint exception: {:#?}", stack_frame);
}

pub(crate) extern "x86-interrupt" fn double_fault_handler(
    interrupt_stack_frame: InterruptStackFrame,
    _error_code: u64,
) -> ! {
    panic!("Received double fault exception: {interrupt_stack_frame:#?}");
}

pub(crate) extern "x86-interrupt" fn timer_handler(_stack_frame: InterruptStackFrame) {
    println!(".");
    notify_end_of_interrupt(InterruptIndex::Timer);
}

pub(crate) extern "x86-interrupt" fn keyboard_handler(_stack_frame: InterruptStackFrame) {
    let mut ps2_data_port = Port::new(0x60);

    let scan_code: u8 = unsafe { ps2_data_port.read() };
    tasks::keyboard::add_scan_code(scan_code);

    notify_end_of_interrupt(InterruptIndex::Keyboard);
}

pub(crate) extern "x86-interrupt" fn page_fault_handler(
    stack_frame: InterruptStackFrame,
    error_code: PageFaultErrorCode,
) {
    println!(
        "Received page fault addr={:?} err={:?}",
        Cr2::read(),
        error_code,
    );

    println!("Stack frame: {:#?}", stack_frame);
    kernel::hlt_loop();
}

fn notify_end_of_interrupt(interrupt_index: InterruptIndex) {
    unsafe { PICS.lock().notify_end_of_interrupt(interrupt_index.as_u8()) }
}
