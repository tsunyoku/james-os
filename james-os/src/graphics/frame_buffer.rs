use core::ops::Add;
use core::ptr;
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

impl FrameBuffer {
    /// # Panics
    /// May panic if the coordinates are out of bounds.
    #[allow(clippy::many_single_char_names)]
    pub fn write_pixel(&self, x: u64, y: u64, r: u8, g: u8, b: u8) {
        assert!(x < self.width);
        assert!(y < self.height);

        let colour = self.get_colour(r, g, b);
        let address = self.get_address_for_coordinates(x, y);

        unsafe {
            ptr::write_volatile(address.as_mut_ptr::<u32>(), colour);
        }
    }

    #[must_use]
    fn get_address_for_coordinates(&self, x: u64, y: u64) -> VirtAddr {
        self.address.add(y * self.pitch + x * 4)
    }

    #[must_use]
    fn get_colour(&self, r: u8, g: u8, b: u8) -> u32 {
        let mut colour = 0;

        colour |= u32::from(r) << self.red_shift;
        colour |= u32::from(g) << self.green_shift;
        colour |= u32::from(b) << self.blue_shift;

        colour
    }
}
