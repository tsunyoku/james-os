use crate::graphics::embedded_graphics::FrameBufferEmbeddedGraphics;
use crate::graphics::writer::Writer;
use conquer_once::spin::OnceCell;
use ::embedded_graphics::pixelcolor::Rgb888;
use ::embedded_graphics::prelude::{Point, WebColors};
use limine::framebuffer::Framebuffer;
use spin::Mutex;

pub mod embedded_graphics;
pub mod frame_buffer;
pub mod macros;
pub mod rgb;
pub mod writer;

pub static WRITER: OnceCell<Mutex<Writer>> = OnceCell::uninit();

/// # Panics
/// This function may panic if called more than once.
pub fn init(frame_buffer: &Framebuffer) {
    let address = frame_buffer.address().addr();
    let frame_buffer_info = frame_buffer.into();

    let embedded_graphics = unsafe { FrameBufferEmbeddedGraphics::new(address, frame_buffer_info) };

    WRITER
        .try_init_once(|| {
            Mutex::new(Writer {
                display: embedded_graphics,
                position: Point::zero(),
                text_colour: Rgb888::CSS_AQUA,
            })
        })
        .unwrap();
}
