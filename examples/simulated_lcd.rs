use lcd_menu::{LcdMenu, MenuPage, MenuRow, SimulatedLCD, event_loop};

struct AppState {

}

// Main menu
static BASE_PAGE_ROWS : [MenuRow<SimulatedLCD, AppState>; 4] = [
    MenuRow::new_static(b"Menu demo"),
    MenuRow::new_static(b"Scrolling demo")
        .make_link(1),
    MenuRow::new_static(b"Options demo")
        .make_link(0),
    MenuRow::new_static(b"Press 'q' to exit")
];

static SCROLLING_DEMO_ROWS : [MenuRow<SimulatedLCD, AppState>; 6] = [
    MenuRow::new_static(b"Scrolling demo"),
    MenuRow::new_static(b"1. Row"),
    MenuRow::new_static(b"2. Row"),
    MenuRow::new_static(b"3. Row"),
    MenuRow::new_static(b"4. Row"),
    MenuRow::new_static(b"5. Row")
];

static PAGE_LIST : [MenuPage<SimulatedLCD, AppState>; 2] = [
    MenuPage::new(&BASE_PAGE_ROWS, None),
    MenuPage::new(&SCROLLING_DEMO_ROWS, Some(0))
];

fn main() -> std::io::Result<()> {
    let lcd = SimulatedLCD::new((20, 4))?;

    let state = AppState {

    };

    let mut menu : LcdMenu<'_, SimulatedLCD, AppState> = LcdMenu::new_with_state( &PAGE_LIST, lcd, (20, 4), state);
    menu.start()?;

    event_loop(&mut menu)
}