use crate::boot::BootInfo;
use crate::boot::memory::{MAX_MEMORY_REGIONS, MemoryRegion, MemoryType};
use crate::graphics::frame_buffer::FrameBuffer;
use limine::request::{FramebufferRequest, HhdmRequest, MemmapRequest};
use limine::{BaseRevision, RequestsEndMarker, RequestsStartMarker};
use x86_64::VirtAddr;

#[used]
#[unsafe(link_section = ".requests_start_marker")]
static _START_MARKER: RequestsStartMarker = RequestsStartMarker::new();

#[used]
#[unsafe(link_section = ".requests")]
static BASE_REVISION: BaseRevision = BaseRevision::new();

#[used]
#[unsafe(link_section = ".requests")]
static FRAMEBUFFER_REQUEST: FramebufferRequest = FramebufferRequest::new();

#[used]
#[unsafe(link_section = ".requests")]
static MEMORY_MAP_REQUEST: MemmapRequest = MemmapRequest::new();

#[used]
#[unsafe(link_section = ".requests")]
static HHDM_REQUEST: HhdmRequest = HhdmRequest::new();

#[used]
#[unsafe(link_section = ".requests_end_marker")]
static _END_MARKER: RequestsEndMarker = RequestsEndMarker::new();

/// # Panics
/// May panic if limine requests are not in the expected state.
pub fn collect_limine_boot_info() -> BootInfo {
    assert!(BASE_REVISION.is_supported());

    let memory_map = MEMORY_MAP_REQUEST
        .response()
        .expect("failed to get memory map from limine");

    let physical_memory_offset = VirtAddr::new(
        HHDM_REQUEST
            .response()
            .expect("failed to get higher half from limine")
            .offset,
    );

    let frame_buffer = FRAMEBUFFER_REQUEST
        .response()
        .and_then(|r| r.framebuffers().first())
        .map(|f| FrameBuffer {
            address: VirtAddr::new(f.address().addr() as u64),
            width: f.width,
            height: f.height,
            pitch: f.pitch,
            red_shift: f.red_mask_shift,
            green_shift: f.green_mask_shift,
            blue_shift: f.blue_mask_shift,
        });

    let mut memory_regions: [MemoryRegion; MAX_MEMORY_REGIONS] =
        [MemoryRegion::default(); MAX_MEMORY_REGIONS];
    let mut memory_map_position = 0;

    for entry in memory_map.entries() {
        let memory_region = MemoryRegion {
            base: entry.base,
            length: entry.length,
            memory_type: match entry.type_ {
                limine::memmap::MEMMAP_USABLE => MemoryType::Usable,
                _ => MemoryType::Reserved,
            },
        };

        memory_regions[memory_map_position] = memory_region;
        memory_map_position += 1;
    }

    BootInfo {
        memory_map: memory_regions,
        memory_map_position,
        physical_memory_offset,
        frame_buffer,
    }
}
