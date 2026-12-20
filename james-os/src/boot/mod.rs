use x86_64::VirtAddr;
use crate::boot::frame_buffer::FrameBuffer;
use crate::boot::memory::{MemoryRegion, MAX_MEMORY_REGIONS};

pub mod limine;
pub mod memory;
pub mod frame_buffer;

pub struct BootInfo {
    memory_map: [MemoryRegion; MAX_MEMORY_REGIONS],
    memory_map_position: usize,
    pub physical_memory_offset: VirtAddr,
    pub frame_buffer: Option<FrameBuffer>,
}

impl BootInfo {
    #[must_use]
    pub fn memory_map(&self) -> &[MemoryRegion] {
        &self.memory_map[..self.memory_map_position]
    }
}
