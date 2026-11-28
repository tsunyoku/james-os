use crate::{allocator, gdt, interrupts, memory};
use bootloader::BootInfo;
use x86_64::VirtAddr;

/// # Panics
/// May panic if initialising the heap fails.
pub fn init(boot_info: &'static BootInfo) {
    gdt::init();
    interrupts::init();

    let physical_memory_offset = VirtAddr::new(boot_info.physical_memory_offset);
    let mut mapper = unsafe { memory::init(physical_memory_offset) };
    let mut frame_allocator = unsafe { memory::BootInfoFrameAllocator::new(&boot_info.memory_map) };

    allocator::init_heap(&mut mapper, &mut frame_allocator).expect("failed to initialise heap");
}

pub fn hlt_loop() -> ! {
    loop {
        x86_64::instructions::hlt();
    }
}
