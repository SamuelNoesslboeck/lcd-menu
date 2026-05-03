#![crate_name = "lcd_menu"]
#![cfg_attr(not(feature = "simulated"), no_std)]

use core::cell::Cell;

/* Submodules */
#[cfg(feature = "simulated")]
mod simulated;
#[cfg(feature = "simulated")]
pub use simulated::*;

#[cfg(test)]
mod test;
/**/

pub trait Display {
    type Error;

    fn clear(&mut self) -> Result<(), Self::Error>;

    fn write_row(&mut self, row_id : usize, text : &[u8]) -> Result<(), Self::Error>;
}

/// A no-std, zero-allocations interactive LCD-Menu
pub struct LcdMenu<'a, D : Display, S, const C : usize, const R : usize> {
    base_page : &'a MenuPage<'a, D, S, C, R>,
    current_page : &'a MenuPage<'a, D, S, C, R>,
    
    pub lcd : D, 
    pub state : S
}

// Helper implementation
impl<'a, D : Display, const C : usize, const R : usize> LcdMenu<'a, D, (), C, R> {
    /// Creates a new LCD-Menu without a state using the base page and the display specified
    pub const fn new(base_page : &'a MenuPage<'a, D, (), C, R>, lcd : D) -> Self {
        Self::new_with_state(base_page, lcd, ())
    }
}

impl<'a, D : Display, S, const C : usize, const R : usize> LcdMenu<'a, D, S, C, R> {
    /// Creates a new menu with a given state using the base page and the display specified
    pub const fn new_with_state(base_page : &'a MenuPage<'a, D, S, C, R>, lcd : D, state : S) -> Self {
        Self {
            current_page: base_page,
            base_page,

            lcd, 
            state
        }
    }

    pub fn start(&mut self) -> Result<(), D::Error> {
        self.render_all()
    }

    /// Updates the current page and readies it for use
    pub fn goto_page(&mut self, page : &'a MenuPage<'a, D, S, C, R>) -> Result<(), D::Error> {
        self.current_page = page;
        self.current_page.current_row_id.set(0);    // Go to the top of the page
        self.current_page.scrolled_row_id.set(0);
        self.render_all()      // When going to a new page the whole display is updated
    }

    /// Updates the current page to the base page and readies it for use
    pub fn goto_base_page(&mut self) -> Result<(), D::Error> {
        self.goto_page(self.base_page)
    }

    /// Updates the display to match the current selections etc.
    pub fn render_all(&mut self) -> Result<(), D::Error> {
        self.current_page.render_all(self)
        // TODO: Implement update
    }

    /* Base actions */
        /// Triggers an `up` action in the currently selected element or moves the page up
        pub fn up(&mut self) -> Result<(), D::Error> {
            self.current_page.up(self)
        }

        /// Selects / Deselects the current element
        pub fn select(&mut self) -> Result<(), D::Error> {
            self.current_page.select(self)
        }

        /// Triggers a `down` action in the currently selected element or moves the page down
        pub fn down(&mut self) -> Result<(), D::Error> {
            self.current_page.select(self)
        }
    /**/ 
}

/// A page in the menu, can hold any amount of rows that it accesses through a slice reference. These rows can then be selected
/// with the three menu interaction options `up`, `down` and `select`
pub struct MenuPage<'a, D : Display, S, const C : usize, const R : usize> {
    row_list : &'a [MenuRow<'a, D, S, C, R>],
    current_row_id : Cell<usize>,
    scrolled_row_id : Cell<usize>
}

impl<'a, D : Display, S, const C : usize, const R : usize> MenuPage<'a, D, S, C, R> {
    /// Creates a new menu page with the given rows `row_list`
    /// 
    /// ### Panics
    /// 
    /// The amount of rows cannot be zero, as the logic always required an `active row`
    pub const fn new(row_list : &'a [MenuRow<'a, D, S, C, R>]) -> Self {
        // Logic requires always an active row, so having no rows is not an option!
        if row_list.len() == 0 {
            panic!("Row list length cannot be zero!");
        }

        Self {
            row_list,
            current_row_id: Cell::new(0),
            scrolled_row_id: Cell::new(0)
        }
    }

    /* References */
        /// Returns a reference to the currently active row
        pub fn current_row(&self) -> &MenuRow<'a, D, S, C, R> {
            &self.row_list[self.current_row_id.get()]
        }
    /**/

    /* Base actions */
        /// Triggers an `up` action in the currently selected element or moves the page up  
        pub fn up(&self, menu : &mut LcdMenu<'a, D, S, C, R>) -> Result<(), D::Error> {
            // Check if the current row is selected, passing the action to it if that's the case
            let row_ref = self.current_row();
            if row_ref.is_selected() {
                return row_ref.up(menu);
            } 

            // Set the current row index to one lower or go to end if 0
            //  -> Upwards scroll
            self.current_row_id.update(|v| {
                if v == 0 {
                    // Set the scroll position to the lowest possible
                    self.scrolled_row_id.set(self.row_list.len() - R);
                    self.row_list.len() - 1
                } else {
                    // Go up with the selected element if it is the top element
                    self.scrolled_row_id.update(|s_v| {
                        if s_v == v {
                            v - 1
                        } else {
                            s_v
                        }
                    });

                    v - 1
                }
            });

            // When scrolling the display has to updated fully
            menu.render_all()
        }

        /// Selects / Deselects the current element
        pub fn select(&self, menu : &mut LcdMenu<'a, D, S, C, R>) -> Result<(), D::Error> {
            // Select always gets passed to the element, which then decides how to handle it
            self.current_row().select(menu)
        }

        /// Triggers a `down` action in the currently selected element or moves the page down
        pub fn down(&self, menu : &mut LcdMenu<'a, D, S, C, R>) -> Result<(), D::Error> {
            // Check if the current row is selected, passing the action to it if that's the case
            let row_ref = self.current_row();
            if row_ref.is_selected() {
                return row_ref.up(menu); 
            } 

            // Set the current row index to one higher or to 0 if on end
            //  -> Downwards scroll
            self.current_row_id.update(|v| {
                if v == (self.row_list.len() - 1) {
                    self.scrolled_row_id.set(0);    // Scroll all the way up
                    0
                } else {
                    // Scroll down if the selected element is on the last place
                    self.scrolled_row_id.update(|s_v| {
                        if (v + 1) == (s_v + R) {
                            s_v + 1
                        } else {
                            s_v
                        }
                    });

                    v + 1
                }
            });

            // When scrolling the display has to be updated fully
            menu.render_all()
        }
    /**/ 

    /// Renders a single row of the display
    pub fn render_row(&self, row_id : usize, menu : &mut LcdMenu<'a, D, S, C, R>) -> Result<(), D::Error> {
        if row_id >= R {
            panic!("Row ID out of bounds!");
        }

        let index = self.scrolled_row_id.get() + row_id;

        if index < self.row_list.len() {
            self.row_list[index].render(menu, row_id)
        } else {
            // TODO: Maybe add a clear line here? 
            Ok(())
        }
    }

    /// Renders the current configuration to the display
    pub fn render_all(&self, menu : &mut LcdMenu<'a, D, S, C, R>) -> Result<(), D::Error> {
        menu.lcd.clear()?;

        for i in 0 .. R {
            self.render_row(i, menu)?;
        }

        Ok(())
    }
}

pub struct MenuRow<'a, D : Display, S, const C : usize, const R : usize> {
    row_type : RowType<'a, D, S, C, R>,
    
    /// Determines what should happen if the row gets selected, `None` if it is not selectable
    on_select : Option<SelectType<'a, D, S, C, R>>,
    /// Whether or not the current row is being selected
    selected : Cell<bool>
}

impl<'a, D : Display, S, const C : usize, const R : usize> MenuRow<'a, D, S, C, R> {
    pub const fn new_static(text : &'a [u8]) -> Self {
        Self {
            row_type: RowType::StaticText(text),

            on_select: None,
            selected: Cell::new(false)
        }
    }

    pub const fn make_link(mut self, page : &'a MenuPage<'a, D, S, C, R>) -> Self {
        self.on_select = Some(SelectType::Link(page));
        self
    }

    pub const fn make_button(mut self, on_click : fn(&mut LcdMenu<'a, D, S, C, R>)) -> Self {
        self.on_select = Some(SelectType::Button(on_click));
        self
    }

    pub fn is_selected(&self) -> bool {
        self.selected.get()
    }

    /* Base actions */
        /// Triggers an `up` action in the element
        pub fn up(&self, menu : &mut LcdMenu<'a, D, S, C, R>) -> Result<(), D::Error> {
            if let Some(SelectType::Option(on_up, _)) = self.on_select {
                on_up(menu);
                // TODO: Update display
            } else {
                // Make sure the element is not selected, as it cannot be
                self.selected.set(false);  
            }

            Ok(())
        }

        /// Triggers a `select` action in the element
        pub fn select(&self, menu : &mut LcdMenu<'a, D, S, C, R>) -> Result<(), D::Error> {
            match self.on_select {
                Some(SelectType::Link(page)) => {
                    menu.goto_page(page)?       // Go to the linked page
                },
                Some(SelectType::Button(on_click)) => {
                    on_click(menu);     // Click the button
                    // TODO: Update the button field
                },
                Some(SelectType::Option(_, _)) => {
                    self.selected.update(|v| !v);   // Select / Deselect the option
                }
                _ => { }    // Not selectable
            };

            Ok(())
        }

        /// Triggers a `down` action in the element
        pub fn down(&self, menu : &mut LcdMenu<'a, D, S, C, R>) -> Result<(), D::Error> {
            if let Some(SelectType::Option(_, on_down)) = self.on_select {
                on_down(menu);
                // TODO: Update rows
            } else {
                // Make sure the element is not selected, as it cannot be
                self.selected.set(false); 
            }

            Ok(())
        }
    /**/ 

    pub fn render(&self, menu : &mut LcdMenu<'a, D, S, C, R>, row_id : usize) -> Result<(), D::Error> {
        match self.row_type {
            RowType::StaticText(text) => {
                menu.lcd.write_row(row_id, text)
            },
            RowType::DynamicText(func) => {
                let mut buffer = [0u8; C];
                func(self, menu, &mut buffer);
                menu.lcd.write_row(row_id, &buffer)
            }
        }
    }
}

/// Represents different kinds of rows that the menu can hold. Enables text to be statically defined or 
/// generated on rendering the row
pub enum RowType<'a, D : Display, S, const C : usize, const R : usize> {
    /// A row of static text that is the same every time (general text)
    StaticText(&'a [u8]),
    /// Dynamic text is rendered when opening the page (Info that does not need to be updated)
    DynamicText(fn(&MenuRow<'a, D, S, C, R>, &mut LcdMenu<'a, D, S, C, R>, &mut [u8]))
}


pub enum SelectType<'a, D : Display, S, const C : usize, const R : usize> {
    Link(&'a MenuPage<'a, D, S, C, R>),
    Button(fn(&mut LcdMenu<'a, D, S, C, R>)),
    Option(fn(&mut LcdMenu<'a, D, S, C, R>), fn(&mut LcdMenu<'a, D, S, C, R>))
}