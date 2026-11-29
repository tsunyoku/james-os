use crate::graphics::frame_buffer::FrameBufferInfo;
use core::ptr::slice_from_raw_parts;
use embedded_graphics::Pixel;
use embedded_graphics::pixelcolor::Rgb888;
use embedded_graphics::prelude::{Dimensions, DrawTarget, Point, Size};
use embedded_graphics::primitives::Rectangle;

pub struct FrameBufferEmbeddedGraphics<'a> {
    buffer: &'a mut [u32],
    info: FrameBufferInfo,
    pixel_pitch: usize,
    bounding_box: Rectangle,
}

impl FrameBufferEmbeddedGraphics<'_> {
    /// # Panics
    /// This function may panic if the frame buffer does not support RGB888.
    /// # Safety
    /// This function is unsafe as it can only assume the frame buffer is mapped at `address`.
    #[must_use]
    pub unsafe fn new(address: usize, info: FrameBufferInfo) -> Self {
        assert_eq!(
            u32::from(info.bits_per_pixel),
            u32::BITS,
            "bits_per_pixel does not support RGB888"
        );

        let buffer_ptr = slice_from_raw_parts(
            address as *mut u32,
            usize::try_from(info.pitch * info.height).unwrap() / size_of::<u32>(),
        );

        Self {
            buffer: unsafe { &mut *buffer_ptr.cast_mut() },
            info,
            pixel_pitch: usize::try_from(info.pitch).unwrap() / size_of::<u32>(),
            bounding_box: Rectangle {
                top_left: Point::zero(),
                size: Size {
                    width: info.width.try_into().unwrap(),
                    height: info.height.try_into().unwrap(),
                },
            },
        }
    }

    pub fn shift_up(&mut self, amount: usize) {
        self.buffer.copy_within(amount * self.pixel_pitch.., 0);
    }
}

impl Dimensions for FrameBufferEmbeddedGraphics<'_> {
    fn bounding_box(&self) -> Rectangle {
        self.bounding_box
    }
}

impl DrawTarget for FrameBufferEmbeddedGraphics<'_> {
    type Color = Rgb888;
    type Error = !;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = Pixel<Self::Color>>,
    {
        let bounding_box = self.bounding_box();

        pixels
            .into_iter()
            .filter(|Pixel(point, _colour)| bounding_box.contains(*point))
            .for_each(|Pixel(point, colour)| {
                let pixel_index = point.y as usize * self.pixel_pitch + point.x as usize;
                self.buffer[pixel_index] = self.info.pixel_info.build_pixel(colour);
            });

        Ok(())
    }

    fn fill_solid(&mut self, area: &Rectangle, color: Self::Color) -> Result<(), Self::Error> {
        let area = area.intersection(&self.bounding_box);

        let pixel = self.info.pixel_info.build_pixel(color);
        let width = area.size.width as usize;
        let top_left_x = area.top_left.x as usize;

        for y in area.top_left.y as usize..area.top_left.y as usize + area.size.height as usize {
            let pixel_index = y * self.pixel_pitch + top_left_x;
            let pixels = &mut self.buffer[pixel_index..pixel_index + width];
            pixels.fill(pixel);
        }

        Ok(())
    }
}
