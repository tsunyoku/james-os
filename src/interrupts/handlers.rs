use crate::interrupts::pics::PICS;
use crate::{print, println};
use x86_64::structures::idt::InterruptStackFrame;
use crate::interrupts::InterruptIndex;

pub(crate) extern "x86-interrupt" fn breakpoint_handler(stack_frame: InterruptStackFrame) {
    println!("Received breakpoint exception: {:#?}", stack_frame);
}

pub(crate) extern "x86-interrupt" fn double_fault_handler(
    interrupt_stack_frame: InterruptStackFrame,
    _error_code: u64,
) -> ! {
    panic!(
        "Received double fault exception: {:#?}",
        interrupt_stack_frame
    );
}

pub(crate) extern "x86-interrupt" fn timer_handler(_stack_frame: InterruptStackFrame) {
    print!(".");

    unsafe { PICS.lock().notify_end_of_interrupt(InterruptIndex::Timer.as_u8()) }
}
