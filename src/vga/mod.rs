use lazy_static::lazy_static;
use spin::Mutex;
use crate::vga::buffer::Buffer;
use crate::vga::colour::{Colour, ColourCode};
use crate::vga::writer::VgaWriter;

pub mod colour;
pub mod buffer;
pub mod writer;
pub mod macros;

lazy_static! {
    pub static ref WRITER: Mutex<VgaWriter> = Mutex::new(VgaWriter {
        column_position: 0,
        colour_code: ColourCode::new(Colour::Cyan, Colour::Black),
        buffer: unsafe { &mut *(0xb8000 as *mut Buffer) },
    });
}