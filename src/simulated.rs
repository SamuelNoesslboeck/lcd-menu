use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEvent},
    execute,
    terminal::{self, Clear, ClearType},
};

use crate::{Display, LcdMenu};

pub struct SimulatedLCD { }

impl SimulatedLCD {
    pub fn new() -> std::io::Result<Self> {
        let mut stdout = std::io::stdout();
        execute!(stdout, terminal::Clear(ClearType::All), cursor::Hide)?;
        Ok(Self { })
    }

    pub fn cleanup(&self) -> std::io::Result<()> {
        let mut stdout = std::io::stdout();
        execute!(stdout, cursor::Show)?;
        terminal::disable_raw_mode()?;
        Ok(())
    }
}

impl Display for SimulatedLCD {
    type Error = std::io::Error;

    fn clear(&mut self) -> std::io::Result<()> {
        let mut stdout = std::io::stdout();
        execute!(stdout, terminal::Clear(ClearType::All))?;
        Ok(())
    }

    fn write_row(&mut self, row_id : usize, text : &[u8]) -> Result<(), Self::Error> {
        let text_str = std::str::from_utf8(text).unwrap_or("Invalid UTF-8");
        // Move cursor to the specific row and print the text
        execute!(
            std::io::stdout(),
            cursor::MoveTo(0, row_id as u16),
            Clear(ClearType::CurrentLine)
        ).unwrap();
        println!("{}", text_str);
        Ok(())
    }
}

pub fn event_loop<S, const C : usize, const R : usize>(menu : &mut LcdMenu<SimulatedLCD, S, C, R>) -> std::io::Result<()> {
    loop {
        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(KeyEvent { code, .. }) = event::read()? {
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

    Ok(())
}