pub mod fixed_size;
pub mod linked_list;

use crate::allocator::fixed_size::LockedFixedSizeBlockAllocator;
use x86_64::VirtAddr;
use x86_64::structures::paging::mapper::MapToError;
use x86_64::structures::paging::{FrameAllocator, Mapper, Page, PageTableFlags, Size4KiB};

pub const HEAP_START: usize = 0x_7270_7270_0000;
pub const HEAP_SIZE: usize = 100 * 1024;

#[global_allocator]
static ALLOCATOR: LockedFixedSizeBlockAllocator = LockedFixedSizeBlockAllocator::empty();

/// # Errors
/// Returns an error if frame allocation or page table mapping fails.
pub fn init_heap(
    mapper: &mut impl Mapper<Size4KiB>,
    frame_allocator: &mut impl FrameAllocator<Size4KiB>,
) -> Result<(), MapToError<Size4KiB>> {
    let page_range = {
        let heap_start = VirtAddr::new(HEAP_START as u64);
        let heap_end = heap_start + HEAP_SIZE as u64 - 1;

        let heap_start_page = Page::containing_address(heap_start);
        let heap_end_page = Page::containing_address(heap_end);

        Page::range_inclusive(heap_start_page, heap_end_page)
    };

    for page in page_range {
        let frame = frame_allocator
            .allocate_frame()
            .ok_or(MapToError::FrameAllocationFailed)?;

        let flags = PageTableFlags::PRESENT | PageTableFlags::WRITABLE;

        unsafe { mapper.map_to(page, frame, flags, frame_allocator)?.flush() };
    }

    unsafe { ALLOCATOR.lock().init(HEAP_START, HEAP_SIZE) };

    Ok(())
}

// Alternative, more performant implementation could be `(address + alignment - 1) & !(alignment - 1)` as alignment is guaranteed to be a power of two.
// If I really wanted to prioritise performance then this should be aligning downwards anyway.
// For now, I've chosen this implementation for readability.
#[must_use]
pub fn align_address_upwards(address: usize, alignment: usize) -> usize {
    let remainder = address % alignment;

    if remainder == 0 {
        address
    } else {
        address - remainder + alignment
    }
}
