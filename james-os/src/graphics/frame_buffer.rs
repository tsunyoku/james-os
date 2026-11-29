use crate::graphics::rgb::RgbPixelInfo;
use limine::framebuffer::Framebuffer;

#[derive(Debug, Clone, Copy)]
pub struct FrameBufferInfo {
    pub width: u64,
    pub height: u64,
    pub pitch: u64,
    pub bits_per_pixel: u16,
    pub pixel_info: RgbPixelInfo,
}

impl From<&Framebuffer> for FrameBufferInfo {
    fn from(value: &Framebuffer) -> Self {
        FrameBufferInfo {
            width: value.width,
            height: value.height,
            pitch: value.pitch,
            bits_per_pixel: value.bpp,
            pixel_info: RgbPixelInfo {
                red_mask_size: value.red_mask_size,
                red_mask_shift: value.red_mask_shift,
                green_mask_size: value.green_mask_size,
                green_mask_shift: value.green_mask_shift,
                blue_mask_size: value.blue_mask_size,
                blue_mask_shift: value.blue_mask_shift,
            },
        }
    }
}
