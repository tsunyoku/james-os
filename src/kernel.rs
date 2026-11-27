use crate::{gdt, interrupts};

pub fn init() {
    gdt::init();
    interrupts::init();
}

pub fn hlt_loop() -> ! {
    loop {
        x86_64::instructions::hlt();
    }
}
