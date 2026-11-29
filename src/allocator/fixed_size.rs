use crate::allocator::linked_list::LinkedListAllocator;
use crate::utils::lock::Locked;
use core::alloc::{GlobalAlloc, Layout};

const BLOCK_SIZES: &[usize] = &[8, 16, 32, 64, 128, 256, 512, 1024, 2048];

pub type LockedFixedSizeBlockAllocator = Locked<FixedSizeBlockAllocator>;

impl LockedFixedSizeBlockAllocator {
    pub(crate) const fn empty() -> Self {
        Locked::new(FixedSizeBlockAllocator::new())
    }
}

pub struct FixedSizeBlockAllocator {
    list_heads: [Option<&'static mut ListNode>; BLOCK_SIZES.len()],
    fallback_allocator: LinkedListAllocator,
}

/// Basic fixed size allocator. Falls back to a linked-list allocator when there isn't a suitable block for a given alloc.
/// This is currently chosen as the allocator for the kernel, as it is faster than the linked-list allocator at the cost of worse memory utilisation.
/// Flaws:
/// - Block sizes must be a power of two since allocation relies on using them for alignment, limiting options to optimise block sizes or memory utilisation
/// - Blocks are allocated lazily with the fallback calculator, meaning initial allocation per block size is slow
/// - Blocks are never freed, so internal fragmentation worsens as more memory is allocated and could eventually lead to memory starvation
/// - Fallback allocation should probably use paging when allocations exceed 4KiB. This would prevent fragmentation for those allocations
impl FixedSizeBlockAllocator {
    const fn new() -> Self {
        Self {
            list_heads: [const { None }; BLOCK_SIZES.len()],
            fallback_allocator: LinkedListAllocator::new(),
        }
    }

    /// # Safety
    /// This function is unsafe as it can only assume the provided heap is valid, unused memory.
    pub unsafe fn init(&mut self, heap_start: usize, heap_size: usize) {
        unsafe {
            self.fallback_allocator.init(heap_start, heap_size);
        }
    }

    /// # Safety
    /// This function is unsafe as it can only assume that the layout is non-zero.
    pub(crate) unsafe fn alloc(&mut self, layout: Layout) -> *mut u8 {
        match get_list_index(&layout) {
            Some(list_index) => {
                if let Some(node) = self.list_heads[list_index].take() {
                    self.list_heads[list_index] = node.next.take();
                    core::ptr::from_mut::<ListNode>(node).cast::<u8>()
                } else {
                    let block_size = BLOCK_SIZES[list_index];
                    let block_align = block_size;

                    let layout = Layout::from_size_align(block_size, block_align).unwrap();

                    unsafe { self.fallback_allocator.alloc(layout) }
                }
            }
            None => unsafe { self.fallback_allocator.alloc(layout) },
        }
    }

    /// # Safety
    /// This function is unsafe as it can only assume that this allocator is responsible for `ptr`, and that `layout` matches its allocation.
    pub(crate) unsafe fn dealloc(&mut self, ptr: *mut u8, layout: Layout) {
        match get_list_index(&layout) {
            Some(index) => {
                let new_node = ListNode {
                    next: self.list_heads[index].take(),
                };

                assert!(size_of::<ListNode>() <= BLOCK_SIZES[index]);
                assert!(align_of::<ListNode>() <= BLOCK_SIZES[index]);

                // we trust that alignment is safe here because the given pointer must have been allocated from a list node
                #[allow(clippy::cast_ptr_alignment)]
                let new_node_ptr = ptr.cast::<ListNode>();

                unsafe {
                    new_node_ptr.write(new_node);
                    self.list_heads[index] = Some(&mut *new_node_ptr);
                }
            }
            None => unsafe { self.fallback_allocator.dealloc(ptr, layout) },
        }
    }
}

fn get_list_index(layout: &Layout) -> Option<usize> {
    let required_block_size = layout.size().max(layout.align());
    BLOCK_SIZES.iter().position(|&s| s >= required_block_size)
}

unsafe impl GlobalAlloc for Locked<FixedSizeBlockAllocator> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let mut allocator = self.lock();
        unsafe { allocator.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        let mut allocator = self.lock();
        unsafe { allocator.dealloc(ptr, layout) }
    }
}

struct ListNode {
    next: Option<&'static mut ListNode>,
}
