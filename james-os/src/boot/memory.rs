pub const MAX_MEMORY_REGIONS: usize = 128;

#[derive(PartialEq, Eq, Default, Copy, Clone)]
pub enum MemoryType {
    Usable,

    #[default]
    Reserved,
}

#[derive(Default, Copy, Clone)]
pub struct MemoryRegion {
    pub base: u64,
    pub length: u64,
    pub memory_type: MemoryType,
}
