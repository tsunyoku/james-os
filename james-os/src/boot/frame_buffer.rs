use x86_64::VirtAddr;

pub struct FrameBuffer {
    pub address: VirtAddr,
    pub width: u64,
    pub height: u64,
    pub pitch: u64,
    pub red_shift: u8,
    pub green_shift: u8,
    pub blue_shift: u8,
}
