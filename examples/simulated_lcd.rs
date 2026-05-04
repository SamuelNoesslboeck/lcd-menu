//! # Simlated LCD example
//! 
//! This is a simple example of a menu that can be executed on any higher system to display it in console using crossterm
//! 
//! Navigate the menu with:
//! - Up-Arrow
//! - Down-Arrow
//! - Enter
//! 
//! Simulating a rotary encoders two directions of movements and button
//! 
//! Using this simulated menu, the feature "simulated" is required

use lcd_menu::{LcdMenu, MenuPage, MenuRow, SimulatedLCD, event_loop};

/// A custom app state that can hold variables we can use later
struct AppState {
    option_bool : bool,
    option_box : bool, 
    option_int : i32
}

/* Page definitions */
    /// We define the rows for the base page and create a selection of two links to the subpages
    static BASE_PAGE_ROWS : [MenuRow<SimulatedLCD, AppState>; 4] = [
        MenuRow::new_static(b"Menu demo"),
        MenuRow::new_static(b"Scrolling demo")
            .make_link(1),
        MenuRow::new_static(b"Options demo")
            .make_link(2),
        MenuRow::new_static(b"Press 'q' to exit")
    ];

    /// The first subpage is just a page full of static text that can be scroll through easily
    static SCROLLING_DEMO_ROWS : [MenuRow<SimulatedLCD, AppState>; 7] = [
        MenuRow::new_static(b"Scrolling demo"),
        MenuRow::new_static(b"1. Row"),
        MenuRow::new_static(b"2. Row"),
        MenuRow::new_static(b"3. Row"),
        MenuRow::new_static(b"4. Row"),
        MenuRow::new_static(b"5. Row"),
        MenuRow::new_static(b"6. Row")
    ];

    /// The second page showcases all the different types of options that can be created
    static OPTION_DEMO_ROWS : [MenuRow<SimulatedLCD, AppState>; 5] = [
        MenuRow::new_static(b"Option demo"),    // Header line
        // Bool option that can be toggled between `true` / `false`
        MenuRow::new_dynamic(|menu : &mut LcdMenu<'_, SimulatedLCD, AppState>| {
            menu.write_str(b"Bool option: ")?;
            menu.write_bool(menu.state.option_bool)
        }).make_button(|menu| {
            menu.state.option_bool = !menu.state.option_bool;   // Toggle the option on click
        }),
        // Box option (represented by a bool) that can be toggled between `[ ]` / `[X]`
        MenuRow::new_dynamic(|menu : &mut LcdMenu<'_, SimulatedLCD, AppState>| {
            menu.write_box(menu.state.option_box)?;
            menu.write_str(b" Box option")
        }).make_button(|menu| {
            menu.state.option_box = !menu.state.option_box;   // Toggle the box on click
        }),
        // An integer option that can be increased or decreased
        MenuRow::new_dynamic(|menu : &mut LcdMenu<'_, SimulatedLCD, AppState>| {
            menu.write_str(b"Integer option: ")?;
            menu.write_int(menu.state.option_int)
        }).make_option(|menu| {
            menu.state.option_int += 1;
        }, |menu| {
            menu.state.option_int -= 1;
        }),
        // Return link to the base page
        MenuRow::new_static(b" <- Return")
            .make_return()
    ];

    /// Total list of pages, the ID of a page is it's position in the array, base page is always index `0`
    static PAGE_LIST : [MenuPage<SimulatedLCD, AppState>; 3] = [
        MenuPage::new(&BASE_PAGE_ROWS, None),
        MenuPage::new(&SCROLLING_DEMO_ROWS, Some(0)),
        MenuPage::new(&OPTION_DEMO_ROWS, Some(0))
    ];
/**/

fn main() -> std::io::Result<()> {
    let lcd = SimulatedLCD::new((20, 4))?;

    let state = AppState {
        option_bool: false,
        option_box: false,
        option_int: 0
    };

    let mut menu : LcdMenu<'_, SimulatedLCD, AppState> = LcdMenu::new_with_state( &PAGE_LIST, lcd, (20, 4), state);
    menu.start()?;

    // Listen for events
    event_loop(&mut menu)?;
    menu.lcd.cleanup()
}