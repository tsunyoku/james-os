use crate::vga::buffer::Buffer;
use crate::vga::colour::{Colour, ColourCode};
use crate::vga::writer::VgaWriter;
use lazy_static::lazy_static;
use spin::Mutex;

pub mod buffer;
pub mod colour;
pub mod macros;
pub mod writer;

lazy_static! {
    pub static ref WRITER: Mutex<VgaWriter> = Mutex::new(VgaWriter {
        column_position: 0,
        colour_code: ColourCode::new(Colour::Cyan, Colour::Black),
        buffer: unsafe { &mut *(0xb8000 as *mut Buffer) },
    });
}

#[cfg(test)]
mod tests {
    use crate::println;
    use crate::vga::WRITER;
    use crate::vga::buffer::BUFFER_HEIGHT;
    use core::fmt::Write;

    #[test_case]
    fn test_simple_println() {
        println!("test_simple_println output");
    }

    #[test_case]
    fn test_many_println() {
        for i in 0..100 {
            println!("test_many_println output {}", i);
        }
    }

    #[test_case]
    fn test_println_to_vga() {
        let text = "test_println_to_vga input";

        x86_64::instructions::interrupts::without_interrupts(|| {
            let mut writer = WRITER.lock();

            writeln!(writer, "\n{}", text).unwrap();

            for (i, char) in text.chars().enumerate() {
                let screen_char = writer.buffer.chars[BUFFER_HEIGHT - 2][i].read();
                assert_eq!(char::from(screen_char.ascii_character), char);
            }
        });
    }
}
