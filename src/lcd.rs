use core::str::Utf8Error;

use lcd::{Delay, Display, Hardware};

use crate::LcdDisplay;

impl<HW : Hardware + Delay> LcdDisplay for Display<HW> {
    type Error = Utf8Error;

    fn clear(&mut self) -> Result<(), Self::Error> {
        self.clear();
        Ok(())
    }

    fn move_cursor(&mut self, col_id : usize, row_id : usize) {
        self.position(col_id as u8, row_id as u8);
    }

    fn write(&mut self, text : &[u8]) -> Result<(), Self::Error> {
        self.print(
            core::str::from_utf8(text)?
        );
        Ok(())
    }
}