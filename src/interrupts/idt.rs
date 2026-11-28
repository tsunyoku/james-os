use crate::gdt;
use crate::interrupts::InterruptIndex;
use crate::interrupts::handlers;
use lazy_static::lazy_static;
use x86_64::structures::idt::InterruptDescriptorTable;

lazy_static! {
    static ref IDT: InterruptDescriptorTable = {
        let mut idt = InterruptDescriptorTable::new();

        idt.breakpoint.set_handler_fn(handlers::breakpoint_handler);

        unsafe {
            idt.double_fault
                .set_handler_fn(handlers::double_fault_handler)
                .set_stack_index(gdt::DOUBLE_FAULT_IST_INDEX);
        }

        idt.page_fault.set_handler_fn(handlers::page_fault_handler);

        idt[InterruptIndex::Timer.as_u8()].set_handler_fn(handlers::timer_handler);
        idt[InterruptIndex::Keyboard.as_u8()].set_handler_fn(handlers::keyboard_handler);

        idt
    };
}

pub fn init_idt() {
    IDT.load();
}
