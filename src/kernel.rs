use crate::interrupts;

pub fn init() {
    interrupts::init_idt();
}
