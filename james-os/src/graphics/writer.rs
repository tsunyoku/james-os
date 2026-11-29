use crate::graphics::embedded_graphics::FrameBufferEmbeddedGraphics;
use core::fmt;
use embedded_graphics::Drawable;
use embedded_graphics::mono_font::MonoTextStyleBuilder;
use embedded_graphics::mono_font::ascii::FONT_10X20;
use embedded_graphics::pixelcolor::Rgb888;
use embedded_graphics::prelude::{Dimensions, DrawTarget, Point, Primitive, RgbColor, Size};
use embedded_graphics::primitives::{PrimitiveStyleBuilder, Rectangle};
use embedded_graphics::text::{Baseline, Text};
use unicode_segmentation::UnicodeSegmentation;

pub struct Writer<'a> {
    pub display: FrameBufferEmbeddedGraphics<'static>,
    pub position: Point,
    pub text_colour: <FrameBufferEmbeddedGraphics<'a> as DrawTarget>::Color,
}

impl fmt::Write for Writer<'_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let font = FONT_10X20;
        let background_colour = Rgb888::BLACK;

        for c in s.graphemes(true) {
            let height_not_seen = self.position.y + font.character_size.height.cast_signed()
                - self.display.bounding_box().size.height.cast_signed();

            if height_not_seen > 0 {
                self.display.shift_up(height_not_seen as usize);
                self.position.y -= height_not_seen;
            }

            match c {
                "\r" => {}
                "\n" | "\r\n" => {
                    Rectangle::new(
                        self.position,
                        Size::new(
                            self.display.bounding_box().size.width - self.position.x as u32,
                            font.character_size.height,
                        ),
                    )
                    .into_styled(
                        PrimitiveStyleBuilder::new()
                            .fill_color(background_colour)
                            .build(),
                    )
                    .draw(&mut self.display)
                    .map_err(|_| fmt::Error)?;

                    self.position.y += font.character_size.height.cast_signed();
                    self.position.x = 0;
                }
                c => {
                    let style = MonoTextStyleBuilder::new()
                        .font(&font)
                        .text_color(self.text_colour)
                        .background_color(background_colour)
                        .build();

                    self.position = Text::with_baseline(c, self.position, style, Baseline::Top)
                        .draw(&mut self.display)
                        .map_err(|_| fmt::Error)?;

                    if self.position.x as u32 + font.character_size.width
                        > self.display.bounding_box().size.width
                    {
                        self.position.y += font.character_size.height.cast_signed();
                        self.position.x = 0;
                    }
                }
            }
        }

        Ok(())
    }
}
