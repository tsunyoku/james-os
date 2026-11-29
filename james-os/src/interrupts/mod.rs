use crate::interrupts::pics::PIC_1_OFFSET;

pub mod handlers;
pub mod idt;
pub mod pics;

pub fn init() {
    idt::init_idt();
    pics::init_pics();
}

#[derive(Debug, Clone, Copy)]
#[repr(u8)]
pub enum InterruptIndex {
    Timer = PIC_1_OFFSET,
    Keyboard,
}

impl InterruptIndex {
    fn as_u8(self) -> u8 {
        self as u8
    }
}

#[cfg(test)]
mod tests {
    #[test_case]
    fn test_breakpoint_exception() {
        x86_64::instructions::interrupts::int3();
    }
}
