use std::io::Write;

use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind},
    execute,
    terminal::{self, ClearType},
};

use crate::{LcdDisplay, LcdMenu};

/// A helper structure to simulate an LCD display in your computer console to debug menus
pub struct SimulatedLCD { 
    dim : (usize, usize)
}

impl SimulatedLCD {
    /// Creates a new display with the given dimenions `dim` (cols, rows)
    pub fn new(dim : (usize, usize)) -> std::io::Result<Self> {
        let mut stdout = std::io::stdout();
        execute!(stdout, terminal::Clear(ClearType::All), cursor::Hide)?;
        Ok(Self { 
            dim
        })
    }

    /// 
    pub fn cleanup(&self) -> std::io::Result<()> {
        let mut stdout = std::io::stdout();
        execute!(stdout, cursor::Show)?;
        terminal::disable_raw_mode()?;
        Ok(())
    }
}

impl LcdDisplay for SimulatedLCD {
    type Error = std::io::Error;

    fn clear(&mut self) -> std::io::Result<()> {
        let mut stdout = std::io::stdout();
        execute!(stdout, terminal::Clear(ClearType::All))?;

        execute!(
            std::io::stdout(),
            cursor::MoveTo(0, 0)
        )?;

        // Build LCD
        println!("┌{}┐", "─".repeat(self.dim.0));
        for _ in 0 .. self.dim.1 {
            println!("|{}|", " ".repeat(self.dim.0));
        }
        println!("└{}┘", "─".repeat(self.dim.0));

        Ok(())
    }

    fn move_cursor(&mut self, col_id : usize, row_id : usize) {
        if col_id >= self.dim.0 {
            panic!("Column ID out of bounds! (Given: {}, Size: {})", col_id, self.dim.0);
        } 

        if row_id >= self.dim.1 {
            panic!("Row ID out of bounds! (Given: {}, Size: {})", row_id, self.dim.1);
        } 

        // Move cursor to the specific row and print the text
        execute!(
            std::io::stdout(),
            cursor::MoveTo(col_id as u16 + 1, row_id as u16 + 1)
        ).unwrap();
    }

    fn write(&mut self, text : &[u8]) -> Result<(), Self::Error> {
        let text_str = std::str::from_utf8(&text).unwrap_or("Invalid UTF-8");

        print!("{}", text_str);
        std::io::stdout().flush()?;
        Ok(())
    }
}

/// A general event loop for simulating a menu
/// 
/// - `up` actions are given with the up-arrow
/// - `down` actions are given with the down-arrow
/// - `select` actions are given with the enter key
pub fn event_loop<S>(menu : &mut LcdMenu<SimulatedLCD, S>) -> std::io::Result<()> {
    loop {
        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(KeyEvent { code, kind, .. }) = event::read()? {
                if kind == KeyEventKind::Press {
                    match code {
                        KeyCode::Up => {
                            menu.up()?;
                        }
                        KeyCode::Down => {
                            menu.down()?;
                        }
                        KeyCode::Enter => {
                            menu.select()?;
                        }
                        KeyCode::Char('q') => break, // Exit condition
                        _ => {}
                    }
                }
            }
        }
    }

    menu.lcd.clear()?;

    Ok(())
}