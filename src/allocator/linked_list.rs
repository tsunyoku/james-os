use crate::allocator::align_address_upwards;
use crate::utils::lock::Locked;
use core::alloc::{GlobalAlloc, Layout};
use core::ptr;

pub type LockedLinkedListAllocator = Locked<LinkedListAllocator>;

impl LockedLinkedListAllocator {
    pub(crate) const fn empty() -> Self {
        Locked::new(LinkedListAllocator::new())
    }
}

pub struct LinkedListAllocator {
    head: ListNode,
}

/// Basic linked list allocator.
/// Flawed, as nothing merges adjacent freed blocks back together, eventually leading to memory starvation.
impl LinkedListAllocator {
    #[must_use]
    pub(crate) const fn new() -> Self {
        Self {
            head: ListNode::new(0),
        }
    }

    /// # Safety
    /// This function is unsafe as it can only assume the provided heap is valid, unused memory.
    pub unsafe fn init(&mut self, heap_start: usize, heap_size: usize) {
        unsafe { self.add_free_region(heap_start, heap_size) }
    }

    /// # Safety
    /// This function is unsafe as it can only assume that the layout is non-zero.
    pub(crate) unsafe fn alloc(&mut self, layout: Layout) -> *mut u8 {
        let (size, alignment) = Self::size_align(layout);

        let Some((region, alloc_start)) = self.find_region(size, alignment) else {
            return ptr::null_mut();
        };

        let alloc_end = alloc_start.checked_add(size).expect("overflow");

        let excess_size = region.end_addr() - alloc_end;

        if excess_size > 0 {
            unsafe {
                self.add_free_region(alloc_end, excess_size);
            }
        }

        alloc_start as *mut u8
    }

    /// # Safety
    /// This function is unsafe as it can only assume that this allocator is responsible for `ptr`, and that `layout` matches its allocation.
    pub(crate) unsafe fn dealloc(&mut self, ptr: *mut u8, layout: Layout) {
        let (size, _alignment) = LinkedListAllocator::size_align(layout);

        unsafe { self.add_free_region(ptr as usize, size) }
    }

    unsafe fn add_free_region(&mut self, address: usize, size: usize) {
        assert_eq!(
            align_address_upwards(address, align_of::<ListNode>()),
            address
        );
        assert!(size >= size_of::<ListNode>());

        let mut node = ListNode::new(size);
        node.next = self.head.next.take();

        let node_ptr = address as *mut ListNode;

        unsafe {
            node_ptr.write(node);
            self.head.next = Some(&mut *node_ptr);
        }
    }

    fn find_region(
        &mut self,
        size: usize,
        alignment: usize,
    ) -> Option<(&'static mut ListNode, usize)> {
        let mut current = &mut self.head;

        while let Some(ref mut region) = current.next {
            if let Ok(alloc_start) = Self::alloc_from_region(region, size, alignment) {
                let next = region.next.take();
                let node = current.next.take().unwrap();

                current.next = next;

                return Some((node, alloc_start));
            }

            current = current.next.as_mut().unwrap();
        }

        None
    }

    fn alloc_from_region(region: &ListNode, size: usize, alignment: usize) -> Result<usize, ()> {
        let alloc_start = align_address_upwards(region.start_addr(), alignment);
        let alloc_end = alloc_start.checked_add(size).ok_or(())?;

        if alloc_end > region.end_addr() {
            return Err(());
        }

        let excess_size = region.end_addr() - alloc_end;

        // if the entire region is not being used, we need enough space to place a new node for the remaining memory
        if excess_size > 0 && excess_size < size_of::<ListNode>() {
            return Err(());
        }

        Ok(alloc_start)
    }

    fn size_align(layout: Layout) -> (usize, usize) {
        let layout = layout
            .align_to(align_of::<ListNode>())
            .expect("failed to align with ListNode")
            .pad_to_align();

        // `layout.size()` refers to the minimum size for this alloc, so we can still take more if needed
        let size = layout.size().max(size_of::<ListNode>());

        (size, layout.align())
    }
}

unsafe impl GlobalAlloc for Locked<LinkedListAllocator> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let mut allocator = self.lock();
        unsafe { allocator.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        let mut allocator = self.lock();
        unsafe { allocator.dealloc(ptr, layout) }
    }
}

impl Default for LinkedListAllocator {
    fn default() -> Self {
        Self::new()
    }
}

struct ListNode {
    size: usize,
    next: Option<&'static mut ListNode>,
}

impl ListNode {
    const fn new(size: usize) -> Self {
        Self { size, next: None }
    }

    fn start_addr(&self) -> usize {
        ptr::from_ref::<Self>(self) as usize
    }

    fn end_addr(&self) -> usize {
        self.start_addr() + self.size
    }
}
