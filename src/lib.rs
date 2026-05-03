#![crate_name = "lcd_menu"]
#![cfg_attr(not(feature = "simulated"), no_std)]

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

    fn write_pos(&mut self, col_id : usize, row_id : usize, text : &[u8]) -> Result<(), Self::Error>; 

    // fn write_row(&mut self, row_id : usize, text : &[u8]) -> Result<(), Self::Error>;
}

/// A no-std, zero-allocations interactive LCD-Menu
pub struct LcdMenu<'a, D : Display, S> {
    page_list : &'a [MenuPage<'a, D, S>],
    /// Number of (columns, rows)
    dim : (usize, usize), 
    
    pub lcd : D, 
    pub state : S,

    // State
    current_page_id : usize,
    current_row_id : usize,
    scrolled_row_id : usize,
    /// Whether or not the current row is being selected
    row_is_selected : bool
}

// Helper implementation
impl<'a, D : Display> LcdMenu<'a, D, ()> {
    /// Creates a new LCD-Menu without a state using the base page and the display specified
    pub const fn new(page_list : &'a [MenuPage<'a, D, ()>], lcd : D, dim : (usize, usize)) -> Self {
        Self::new_with_state(page_list, lcd, dim, ())
    }
}

impl<'a, D : Display, S> LcdMenu<'a, D, S> {
    /// Creates a new menu with a given state using the base page and the display specified
    pub const fn new_with_state(page_list : &'a [MenuPage<'a, D, S>], lcd : D, dim : (usize, usize), state : S) -> Self {
        if page_list.len() == 0 {
            panic!("Page list cannot be empty!");   // Panic fine in constant init
        }

        Self {
            page_list,

            dim,

            lcd, 
            state,

            current_page_id: 0,
            current_row_id: 0,
            scrolled_row_id: 0,
            row_is_selected: false
        }
    }

    pub fn start(&mut self) -> Result<(), D::Error> {
        self.goto_page(0)   // Start at base page
    }

    /* Getters */
        pub fn current_page(&self) -> &'a MenuPage<'a, D, S> {
            &self.page_list[self.current_page_id]
        }

        pub fn current_row(&self) -> &'a MenuRow<'a, D, S> {
            &self.current_page().row_list[self.current_row_id]
        }
    /**/

    /* Scrolling */
        pub fn prev_selectable_row(&self, from : usize) -> Option<usize> {
            let mut index = from;
            let page_ref = self.current_page();

            loop {
                // Index updating logic is first to avoid current element
                if index == 0 {
                    index = page_ref.row_list.len();      // Wrap index around
                }

                index -= 1;

                if index == from {
                    break None;        // If we are back at the start, no index is selectable
                }

                // If the analysed row has a select event, it is selectable
                if page_ref.row_list[index].on_select.is_some() {
                    break Some(index);
                }
            }
        }

        pub fn next_selectable_row(&self, from : usize) -> Option<usize> {
            let mut index = from;
            let page_ref = self.current_page();

            loop {
                // Index updating logic is first to avoid current element
                index += 1;

                if index == page_ref.row_list.len() {
                    index = 0;      // Wrap index around
                }

                if index == from {
                    break None;        // If we are back at the start, no index is selectable
                }

                // If the analysed row has a select event, it is selectable
                if page_ref.row_list[index].is_selectable() {
                    break Some(index);
                }
            }
        }

        pub fn goto_line(&mut self, index : usize) -> Result<(), D::Error> {
            let old_index = self.current_row_id;
            self.current_row_id = index;

            // Scrolling up
            if self.current_row_id < self.scrolled_row_id {
                self.scrolled_row_id = self.current_row_id;
                self.render_all()?;

            // Scrolling down
            } else if (self.current_row_id + 1) > (self.scrolled_row_id + self.dim.1) {
                self.scrolled_row_id = self.current_row_id - self.dim.1 + 1;
                self.render_all()?;

            // New line is selected, update both rows
            } else if old_index != self.current_row_id {
                self.render_row(old_index - self.scrolled_row_id)?;
                self.render_row(self.current_row_id - self.scrolled_row_id)?;
            }

            Ok(())
        }
    /**/

    /* Pages */
        /// Updates the current page and readies it for use
        pub fn goto_page(&mut self, page_id : usize) -> Result<(), D::Error> {
            if page_id >= self.page_list.len() {
                panic!("Page ID out of bounds!");
                // TODO: Proper error type?
            }

            self.current_page_id = page_id;

            self.scrolled_row_id = 0;          // Make sure the scrolling is not out of place
            if self.current_page().row_list[0].is_selectable() {
                self.goto_line(0)?;
            } else {
                self.goto_line(
                self.next_selectable_row(0)
                    .unwrap_or(0)
                )?;    
            }
           // Go to the top of the page
            self.render_all()                 // Make sure the page is rendered
        }

        /// Updates the current page to the base page and readies it for use
        pub fn goto_base_page(&mut self) -> Result<(), D::Error> {
            self.goto_page(0)
        }
    /**/


    /* Rendering */
        /// Renders a single row of the display
        pub fn render_row(&mut self, row_id : usize) -> Result<(), D::Error> {
            if row_id >= self.dim.1 {
                panic!("Row ID out of bounds! (Given: {}, Display-Size: {:?})", row_id, self.dim);
                // TODO: Proper error type?
            }

            let index = self.scrolled_row_id + row_id;
            let page_ref = self.current_page();

            if index < page_ref.row_list.len() {
                page_ref.row_list[index].render(self, row_id, self.current_row_id == index)
            } else {
                // TODO: Maybe add a clear line here? 
                Ok(())
            }
        }

        /// Fully renders the display
        pub fn render_all(&mut self) -> Result<(), D::Error> {
            self.lcd.clear()?;

            for i in 0 .. self.dim.1 {
                self.render_row(i)?;
            }

            Ok(())
        }
    /**/

    /* Base actions */
        /// Triggers an `up` action in the currently selected element or moves the page up
        pub fn up(&mut self) -> Result<(), D::Error> {
            // Check if the current row is selected, passing the action to it if that's the case
            let row_ref = self.current_row();
            if self.row_is_selected {
                return row_ref.up(self);
            } 

            // Go to the previous selectable element, looping back downwards if at the top and defaulting to 0 if 
            // there are no selectable elements
            if let Some(selectible) = self.prev_selectable_row(self.current_row_id) {
                self.goto_line(selectible)
            } else {
                // No selectables scroll logic
                if self.scrolled_row_id > 0 {
                    self.scrolled_row_id -= 1;
                    self.current_row_id = self.scrolled_row_id;
                    self.render_all()?;
                }


                Ok(())
            }
        }

        /// Selects / Deselects the current element
        pub fn select(&mut self) -> Result<(), D::Error> {
            // Fallback logic
            if self.prev_selectable_row(self.current_row_id).is_none() {
                if let Some(parent_id) = self.current_page().parent_id {
                    return self.goto_page(parent_id);
                } else {
                    return self.goto_base_page();       // Goto base page if selecting on a info only page without exit
                }
            }

            self.current_row().select(self)?;
            self.render_row(self.current_row_id)
        }

        /// Triggers a `down` action in the currently selected element or moves the page down
        pub fn down(&mut self) -> Result<(), D::Error> {
            // Check if the current row is selected, passing the action to it if that's the case
            let row_ref = self.current_row();
            if self.row_is_selected {
                return row_ref.down(self);
            } 

            // Go to the next selectable element, looping back upwards if at the bottom and defaulting to 0 if 
            // there are no selectable elements
            if let Some(selectible) = self.next_selectable_row(self.current_row_id) {
                self.goto_line(selectible)
            } else {
                // No selectables scroll logic
                if (self.scrolled_row_id + self.dim.1) < self.current_page().row_list.len() {
                    self.scrolled_row_id += 1;
                    self.current_row_id = self.scrolled_row_id;
                    self.render_all()?;
                }

                Ok(())
            }
        }
    /**/ 
}

/// A page in the menu, can hold any amount of rows that it accesses through a slice reference. These rows can then be selected
/// with the three menu interaction options `up`, `down` and `select`
pub struct MenuPage<'a, D : Display, S> {
    row_list : &'a [MenuRow<'a, D, S>],
    parent_id : Option<usize>
}

impl<'a, D : Display, S> MenuPage<'a, D, S> {
    /// Creates a new menu page with the given rows `row_list`
    /// 
    /// ### Panics
    /// 
    /// The amount of rows cannot be zero, as the logic always required an `active row`
    pub const fn new(row_list : &'a [MenuRow<'a, D, S>], parent_id : Option<usize>) -> Self {
        // Logic requires always an active row, so having no rows is not an option!
        if row_list.len() == 0 {
            panic!("Row list length cannot be zero!");      // Panic fine in constant init
        }

        Self {
            row_list,
            parent_id
        }
    }
}

pub struct MenuRow<'a, D : Display, S> {
    row_type : RowType<'a, D, S>,
    /// Determines what should happen if the row gets selected, `None` if it is not selectable
    on_select : Option<SelectType<'a, D, S>>
}

impl<'a, D : Display, S> MenuRow<'a, D, S> {
    pub const fn new_static(text : &'a [u8]) -> Self {
        Self {
            row_type: RowType::StaticText(text),

            on_select: None
        }
    }

    /* In-Line modifiers */
        pub const fn make_link(mut self, page_id : usize) -> Self {
            self.on_select = Some(SelectType::Link(page_id));
            self
        }

        pub const fn make_button(mut self, on_click : fn(&mut LcdMenu<'a, D, S>)) -> Self {
            self.on_select = Some(SelectType::Button(on_click));
            self
        }

        pub const fn make_option(mut self, on_up : fn(&mut LcdMenu<'a, D, S>), on_down : fn(&mut LcdMenu<'a, D, S>)) -> Self {
            self.on_select = Some(SelectType::Option(on_up, on_down));
            self
        }
    /**/

    /* Getters */
        pub fn is_selectable(&self) -> bool {
            self.on_select.is_some()
        }
    /**/

    /* Base actions */
        /// Triggers an `up` action in the element
        pub fn up(&self, menu : &mut LcdMenu<'a, D, S>) -> Result<(), D::Error> {
            if let Some(SelectType::Option(on_up, _)) = self.on_select {
                on_up(menu);
                // TODO: Update display
            } else {
                // Make sure the element is not selected, as it cannot be
                menu.row_is_selected = false; 
            }

            Ok(())
        }

        /// Triggers a `select` action in the element
        pub fn select(&self, menu : &mut LcdMenu<'a, D, S>) -> Result<(), D::Error> {
            match self.on_select {
                Some(SelectType::Return) => {
                    if let Some(parent_id) = menu.current_page().parent_id {
                        menu.goto_page(parent_id)?
                    }
                }
                Some(SelectType::Link(page_id)) => {
                    menu.goto_page(page_id)?       // Go to the linked page
                },
                Some(SelectType::Button(on_click)) => {
                    on_click(menu);     // Click the button
                    // TODO: Update the button field
                },
                Some(SelectType::Option(_, _)) => {
                    menu.row_is_selected = !menu.row_is_selected;  // Select / Deselect the option
                },
                None => { }    // Not selectable
            };

            Ok(())
        }

        /// Triggers a `down` action in the element
        pub fn down(&self, menu : &mut LcdMenu<'a, D, S>) -> Result<(), D::Error> {
            if let Some(SelectType::Option(_, on_down)) = self.on_select {
                on_down(menu);
                // TODO: Update rows
            } else {
                // Make sure the element is not selected, as it cannot be
                menu.row_is_selected = false;
            }

            Ok(())
        }
    /**/ 

    /// Renders this row to the display
    /// 
    /// - `row_id`: Is the ID on the LCD this row will be rendered to
    /// - `active`: Decides whether the row is currently active or not
    pub fn render(&self, menu : &mut LcdMenu<'a, D, S>, row_id : usize, active : bool) -> Result<(), D::Error> {
        let offset;

        // Generates a specific prefix if the row is selectable
        if self.is_selectable() {
            if active {
                if let Some(SelectType::Option(_, _)) = self.on_select {
                    menu.lcd.write_pos(0, row_id, b"=>")?;      // Selected option prefix
                } else {
                    menu.lcd.write_pos(0, row_id, b"> ")?;      // Currently active row
                }
                
            } else {
                menu.lcd.write_pos(0, row_id, b"- ")?;          // General option prefix
            }   
            
            offset = 2;
        } else {
            offset = 0;
        }

        match self.row_type {
            RowType::StaticText(text) => {
                menu.lcd.write_pos(offset, row_id, text)
            },
            RowType::DynamicText(func) => {
                let text = func(self, menu);
                menu.lcd.write_pos(offset, row_id, text)
            }
        }
    }
}

/// Represents different kinds of rows that the menu can hold. Enables text to be statically defined or 
/// generated on rendering the row
pub enum RowType<'a, D : Display, S> {
    /// A row of static text that is the same every time (general text)
    StaticText(&'a [u8]),
    /// Dynamic text is rendered when opening the page (Info that does not need to be updated)
    DynamicText(fn(&MenuRow<'a, D, S>, &mut LcdMenu<'a, D, S>) -> &'a [u8])
}

/// Different types of selections the menu can hold
pub enum SelectType<'a, D : Display, S> {
    /// A quick option to return to the parent page (don't forget to declare the `parent_id` field as `Some(...)` in the page struct!)
    Return,
    /// Link to the page with the given ID (page id is it's position in the page array)
    Link(usize),
    /// A "button" field that will execute the given function when selected
    Button(fn(&mut LcdMenu<'a, D, S>)),
    /// An option that can be selected and will then be passed the `up` and `down` events
    Option(fn(&mut LcdMenu<'a, D, S>), fn(&mut LcdMenu<'a, D, S>))
}