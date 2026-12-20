pub use crate::boot::BootInfo;
use crate::{allocator, gdt, graphics, interrupts, memory};
use conquer_once::spin::OnceCell;

static BOOT_INFO: OnceCell<BootInfo> = OnceCell::uninit();

/// # Panics
/// May panic if initialising the heap fails.
pub fn init(boot_info: BootInfo) {
    BOOT_INFO
        .try_init_once(|| boot_info)
        .expect("kernel::init should only be called once");

    let borrowed_boot_info = unsafe { BOOT_INFO.get_unchecked() };

    if let Some(frame_buffer) = &borrowed_boot_info.frame_buffer {
        graphics::writer::init(frame_buffer);
    }

    gdt::init();
    interrupts::init();

    let mut mapper = unsafe { memory::init(borrowed_boot_info.physical_memory_offset) };
    let mut frame_allocator =
        unsafe { memory::BootInfoFrameAllocator::new(borrowed_boot_info.memory_map()) };

    allocator::init_heap(&mut mapper, &mut frame_allocator).expect("failed to initialise heap");
}

pub fn hlt_loop() -> ! {
    loop {
        x86_64::instructions::hlt();
    }
}
