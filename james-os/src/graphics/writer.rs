use crate::graphics::frame_buffer::FrameBuffer;
use conquer_once::spin::OnceCell;
use core::fmt;
use spin::Mutex;

pub const CHAR_WIDTH: usize = 10;
pub const CHAR_HEIGHT: usize = 20;

pub const MAX_COLUMNS: usize = 240;
pub const MAX_ROWS: usize = 100;

pub static WRITER: OnceCell<Mutex<Writer>> = OnceCell::uninit();

/// # Panics
/// May panic if the frame buffer is too large
#[allow(clippy::large_stack_arrays)]
pub fn init(frame_buffer: &'static FrameBuffer) {
    let frame_width = usize::try_from(frame_buffer.width).expect("Frame buffer width is too large");

    let frame_height =
        usize::try_from(frame_buffer.height).expect("Frame buffer height is too large");

    let writer = Writer {
        frame_buffer,
        columns: usize::max(frame_width / CHAR_WIDTH, MAX_COLUMNS),
        rows: usize::max(frame_height / CHAR_HEIGHT, MAX_ROWS),
        column: 0,
        row: 0,
        text: [[b' '; MAX_COLUMNS]; MAX_ROWS],
    };

    WRITER
        .try_init_once(|| Mutex::new(writer))
        .expect("writer::init should only be called once");
}

pub struct Writer {
    frame_buffer: &'static FrameBuffer,
    columns: usize,
    rows: usize,
    column: usize,
    row: usize,
    text: [[u8; MAX_COLUMNS]; MAX_ROWS],
}

impl Writer {
    fn draw_byte(&mut self, column: usize, row: usize, byte: u8) {
        self.text[column][row] = byte;

        todo!()
    }

    pub fn write_byte(&mut self, byte: u8) {
        // TODO: check if valid character

        match byte {
            b'\n' => self.write_new_line(),
            byte => {
                if self.column >= self.columns {
                    self.write_new_line();
                }

                self.draw_byte(self.column, self.row, byte);
                self.column += 1;
            }
        }
    }

    pub fn write_string(&mut self, s: &str) {
        s.bytes().for_each(|b| self.write_byte(b));
    }

    fn write_new_line(&mut self) {
        self.column = 0;

        if self.row < self.rows - 1 {
            self.row += 1;
            return;
        }

        for row in 0..self.rows {
            for column in 0..self.columns {
                let next_line = if row < self.rows - 1 {
                    self.text[row + 1][column]
                } else {
                    b' '
                };

                self.draw_byte(column, row, next_line);
            }
        }
    }
}

impl fmt::Write for Writer {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.write_string(s);
        Ok(())
    }
}
