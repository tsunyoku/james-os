use crate::interrupts::InterruptIndex;
use crate::interrupts::pics::PICS;
use crate::{kernel, print, println};
use pc_keyboard::{DecodedKey, HandleControl, PS2Keyboard, ScancodeSet1, layouts};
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
    notify_end_of_interrupt(InterruptIndex::Timer);
}

pub(crate) extern "x86-interrupt" fn keyboard_handler(_stack_frame: InterruptStackFrame) {
    static KEYBOARD: spin::Mutex<PS2Keyboard<layouts::Us104Key, ScancodeSet1>> =
        spin::Mutex::new(PS2Keyboard::new(
            ScancodeSet1::new(),
            layouts::Us104Key,
            HandleControl::Ignore,
        ));

    let mut keyboard = KEYBOARD.lock();
    let mut ps2_data_port = Port::new(0x60);

    let scan_code: u8 = unsafe { ps2_data_port.read() };

    if let Ok(Some(key_event)) = keyboard.add_byte(scan_code)
        && let Some(key) = keyboard.process_keyevent(key_event)
    {
        match key {
            DecodedKey::Unicode(char) => print!("{}", char),
            DecodedKey::RawKey(key) => print!("{:?}", key),
        }
    }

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
