use embedded_graphics::pixelcolor::Rgb888;
use embedded_graphics::prelude::RgbColor;

#[derive(Debug, Clone, Copy)]
pub struct RgbPixelInfo {
    pub red_mask_size: u8,
    pub red_mask_shift: u8,
    pub green_mask_size: u8,
    pub green_mask_shift: u8,
    pub blue_mask_size: u8,
    pub blue_mask_shift: u8,
}

impl RgbPixelInfo {
    #[must_use]
    pub fn build_pixel(&self, colour: Rgb888) -> u32 {
        let mut n = 0;

        n |= (u32::from(colour.r()) & ((1 << self.red_mask_size) - 1)) << self.red_mask_shift;
        n |= (u32::from(colour.g()) & ((1 << self.green_mask_size) - 1)) << self.green_mask_shift;
        n |= (u32::from(colour.b()) & ((1 << self.blue_mask_size) - 1)) << self.blue_mask_shift;

        n
    }
}
