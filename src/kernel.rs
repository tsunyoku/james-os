use crate::{gdt, interrupts};

pub fn init() {
    gdt::init();
    interrupts::init_idt();
}
