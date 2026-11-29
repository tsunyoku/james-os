use crate::{allocator, gdt, graphics, interrupts, memory};
use limine::request::{FramebufferResponse, MemmapResponse};
use x86_64::VirtAddr;

pub struct BootInfo {
    pub memory_map: &'static MemmapResponse,
    pub physical_memory_offset: VirtAddr,
    pub frame_buffer: &'static FramebufferResponse,
}

/// # Panics
/// May panic if initialising the heap fails.
pub fn init(boot_info: &BootInfo) {
    // TODO: first frame buffer is probably wrong
    graphics::init(boot_info.frame_buffer.framebuffers().first().unwrap());

    gdt::init();
    interrupts::init();

    let mut mapper = unsafe { memory::init(boot_info.physical_memory_offset) };
    let mut frame_allocator = unsafe { memory::BootInfoFrameAllocator::new(boot_info.memory_map) };

    allocator::init_heap(&mut mapper, &mut frame_allocator).expect("failed to initialise heap");
}

pub fn hlt_loop() -> ! {
    loop {
        x86_64::instructions::hlt();
    }
}
