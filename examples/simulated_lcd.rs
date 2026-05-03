use lcd_menu::{LcdMenu, MenuPage, MenuRow, SimulatedLCD, event_loop};

struct AppState {

}

fn main() -> std::io::Result<()> {
    let lcd = SimulatedLCD::new()?;

    let state = AppState {

    };
    
    // Pages
        let base_page_rows = [
            MenuRow::new_static(b"Main page")
        ];

        let base_page = MenuPage::new(&base_page_rows);
    // 

    let mut menu : LcdMenu<'_, SimulatedLCD, AppState, 20, 4> = LcdMenu::new_with_state(&base_page, lcd, state);
    menu.start()?;

    event_loop(&mut menu)
}