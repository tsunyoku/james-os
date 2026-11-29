use limine::memmap;
use limine::request::MemmapResponse;
use x86_64::registers::control::Cr3;
use x86_64::structures::paging::{FrameAllocator, OffsetPageTable, PageTable, PhysFrame, Size4KiB};
use x86_64::{PhysAddr, VirtAddr};

/// # Safety
/// This function is unsafe as it can only assume that the entire physical memory is mapped at `physical_memory_offset`.
/// This function must only be called once as to not alias the returned `&mut` reference (UB).
#[must_use]
pub unsafe fn init(physical_memory_offset: VirtAddr) -> OffsetPageTable<'static> {
    unsafe {
        let level_4_table = get_active_level_4_table(physical_memory_offset);
        OffsetPageTable::new(level_4_table, physical_memory_offset)
    }
}

/// # Safety
/// This function is unsafe as it can only assume that the entire physical memory is mapped at `physical_memory_offset`.
/// This function must only be called once as to not alias the returned `&mut` reference (UB).
unsafe fn get_active_level_4_table(physical_memory_offset: VirtAddr) -> &'static mut PageTable {
    let (level_4_table_frame, _cr3_flags) = Cr3::read();

    let physical_address = level_4_table_frame.start_address();
    let virtual_address = physical_memory_offset + physical_address.as_u64();

    let page_table_ptr: *mut PageTable = virtual_address.as_mut_ptr();

    unsafe { &mut *page_table_ptr }
}

pub struct BootInfoFrameAllocator {
    memory_map: &'static MemmapResponse,
    next: usize,
}

impl BootInfoFrameAllocator {
    /// # Safety
    /// This function is unsafe as it can only assume that the passed memory map is valid.
    /// "valid" in this context means that all frames marked usable truly are.
    #[must_use]
    pub unsafe fn new(memory_map: &'static MemmapResponse) -> Self {
        Self {
            memory_map,
            next: 0,
        }
    }

    fn usable_frames(&self) -> impl Iterator<Item = PhysFrame> {
        let usable_regions = self
            .memory_map
            .entries()
            .iter()
            .filter(|r| r.type_ == memmap::MEMMAP_USABLE);

        let address_ranges = usable_regions.map(|r| r.base..(r.base + r.length));

        let frame_addresses = address_ranges.flat_map(|r| r.step_by(4096));

        frame_addresses.map(|a| PhysFrame::containing_address(PhysAddr::new(a)))
    }
}

unsafe impl FrameAllocator<Size4KiB> for BootInfoFrameAllocator {
    fn allocate_frame(&mut self) -> Option<PhysFrame<Size4KiB>> {
        // TODO: don't recreate this iterator every time we want to allocate a frame
        let frame = self.usable_frames().nth(self.next);

        self.next += 1;

        frame
    }
}
