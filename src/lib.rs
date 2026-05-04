#![doc = include_str!("../README.md")]
#![crate_name = "lcd_menu"]
#![cfg_attr(not(feature = "simulated"), no_std)]
#![deny(missing_docs)]

/* Submodules */
mod lcd;

#[cfg(feature = "simulated")]
mod simulated;
use itoa::{Buffer, Integer};
#[cfg(feature = "simulated")]
pub use simulated::*;
/**/

/// General trait that can be used to implement various displays
pub trait LcdDisplay {
    /// Error type of the generic display
    type Error;

    /// This function should clear the display completely
    fn clear(&mut self) -> Result<(), Self::Error>;

    /// Moves the LCD cursor to the given position
    fn move_cursor(&mut self, col_id : usize, row_id : usize);

    /// This function should write the `text` given as a byte slice with the length `len`
    fn write(&mut self, text : &[u8]) -> Result<(), Self::Error>; 
}

/// A no-std, zero-allocations interactive LCD-Menu
/// 
/// ### Generics
/// 
/// - `D : LcdDisplay`: The display type used
/// - `S`: Any state type that can be accessed through the interactive functions later to manage variables etc.
pub struct LcdMenu<'a, D : LcdDisplay, S> {
    /// Reference to the list of pages
    page_list : &'a [MenuPage<'a, D, S>],
    /// Number of (columns, rows)
    dim : (usize, usize), 
    
    /// The LCD display in use
    pub lcd : D, 

    // State
    /// A custom user defined state
    pub state : S,

    /// The ID (place in array) of the page that is currently selected, should not be set externally.
    /// Use [Self::goto_page()] and [Self::current_page()]
    current_page_id : usize,
    /// Whether or not the current page has even a single selectable element
    page_has_selectable : bool, 

    /// The ID (place in array) of the row currently selected, the row at this index is *not guaranteed* to be 
    /// a selectable element. It is only if [Self::page_has_selectable] is `true`
    current_row_id : usize,
    /// The ID of the row that is currently displayed on top, this variable is automatically adjusted with up and down actions
    scrolled_row_id : usize,
    /// Whether or not the current row is being selected
    row_is_selected : bool, 

    /// Column position of the writing cursor
    cursor_col : usize,
    /// Row position of the writing cursor
    cursor_row : usize
}

// Helper implementation
impl<'a, D : LcdDisplay> LcdMenu<'a, D, ()> {
    /// Creates a new LCD-Menu without a state using the base page and the display specified
    pub const fn new(page_list : &'a [MenuPage<'a, D, ()>], lcd : D, dim : (usize, usize)) -> Self {
        Self::new_with_state(page_list, lcd, dim,  ())
    }
}

impl<'a, D : LcdDisplay, S> LcdMenu<'a, D, S> {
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
            page_has_selectable: true,

            current_row_id: 0,
            scrolled_row_id: 0,
            row_is_selected: false,

            cursor_col: 0,
            cursor_row: 0
        }
    }

    /// Starts the menu and makes sure everything is setup properly
    pub fn start(&mut self) -> Result<(), D::Error> {
        self.goto_page(0)   // Start at base page
    }

    /* Getters */
        /// Returns a reference to the current page displayed
        pub fn current_page(&self) -> &'a MenuPage<'a, D, S> {
            &self.page_list[self.current_page_id]
        }

        /// Returns the currently active row, it is not guaranteed to be selectable, but the menu preferes selectable rows
        pub fn current_row(&self) -> &'a MenuRow<'a, D, S> {
            &self.current_page().row_list[self.current_row_id]
        }
    /**/

    /* Scrolling */
        /// Returns the first row selectable previous to the row with the given id `from`. The function
        /// will loop back around in the array, meaning the index returned can be a higher than the one given!
        /// 
        /// Returns `None` if there is no selectable element (excluding the starting one)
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

        /// Returns the first row selectable following to the row with the given id `from`. The function
        /// will loop back around in the array, meaning the index returned can be a lower than the one given!
        /// 
        /// Returns `None` if there is no selectable element (excluding the starting one)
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

        /// Returns the first selectable row of a page from the top down. Returns `None` if not a single selectable one has been found
        pub fn first_selectable_row(&self) -> Option<usize> {
            let page_ref = self.current_page();

            for i in 0 .. page_ref.row_list.len() {
                if page_ref.row_list[i].is_selectable() {
                    return Some(i);
                }
            }

            None
        }

        /// Moves the menu to bring the line with the given `index` into view, scrolling accordingly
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
            self.current_row_id = 0;          // Make sure no errors arise
            self.scrolled_row_id = 0;          // Make sure the scrolling is not out of place
    

            // Go to the top of the page or the first selectable element
            if let Some(selectable) = self.first_selectable_row() {
                self.goto_line(selectable)?;
                self.page_has_selectable = true;
            } else {
                self.goto_line(0)?;
                self.page_has_selectable = false;
            }

            self.render_all()                 // Make sure the page is rendered
        }

        /// Updates the current page to the base page and readies it for use
        pub fn goto_base_page(&mut self) -> Result<(), D::Error> {
            self.goto_page(0)
        }
    /**/

    /* Writing helpers */
        /// Moves the internal and LCD cursor to the given location
        pub fn move_cursor(&mut self, col : usize, row : usize) -> Result<(), D::Error> {
            if col > self.dim.0 {
                panic!("Cursor column position out of bounds!");
                // TODO: Maybe proper error type?
            }

            if row > self.dim.1 {
                panic!("Cursor row position out of bounds!");
                // TODO: Maybe proper error type?
            }

            self.lcd.move_cursor(col, row);

            self.cursor_col = col;
            self.cursor_row = row;

            Ok(())
        }

        /// Writes the given byte string `text` to the display, moving the cursor accordingly
        pub fn write_str(&mut self, text : &[u8]) -> Result<(), D::Error> {
            // TODO: Add truncation

            self.lcd.write(text)?;
            self.cursor_col += text.len();
            Ok(())
        }

        /// Writes the given bool variable to the display as text (either `true` / `false`)
        pub fn write_bool(&mut self, b : bool) -> Result<(), D::Error> {
            if b {
                self.write_str(b"true")
            } else {
                self.write_str(b"false")
            }
        }

        /// Writes the given bool to the display, represented by a tick-box (`[ ]` / `[X]`)
        pub fn write_box(&mut self, b : bool) -> Result<(), D::Error> {
            if b {
                self.write_str(b"[X]")
            } else {
                self.write_str(b"[ ]")
            }
        }

        /// Writes the given integer to the display using `itoa`
        pub fn write_int<I : Integer>(&mut self, i : I) -> Result<(), D::Error> {
            let mut buf = Buffer::new();
            self.write_str(buf.format(i).as_bytes())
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

            self.move_cursor(0, row_id)?;

            if index < page_ref.row_list.len() {
                page_ref.row_list[index].render(self, self.current_row_id == index)?;
            } else {
                // TODO: Maybe add a clear line here? 
            }

            // Padd with whitespaces
            for _ in self.cursor_col .. self.dim.0 {
                self.write_str(b" ")?;
            }

            Ok(())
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
                row_ref.up(self)?;
                return self.render_row(self.current_row_id - self.scrolled_row_id);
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
            // Fallback logic for no selectables
            if !self.page_has_selectable {
                if let Some(parent_id) = self.current_page().parent_id {
                    return self.goto_page(parent_id);
                } else {
                    return self.goto_base_page();       // Goto base page if selecting on a info only page without exit
                }
            }

            self.current_row().select(self)?;
            self.render_row(self.current_row_id - self.scrolled_row_id)
        }

        /// Triggers a `down` action in the currently selected element or moves the page down
        pub fn down(&mut self) -> Result<(), D::Error> {
            // Check if the current row is selected, passing the action to it if that's the case
            let row_ref = self.current_row();
            if self.row_is_selected {
                row_ref.down(self)?;
                return self.render_row(self.current_row_id - self.scrolled_row_id);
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
pub struct MenuPage<'a, D : LcdDisplay, S> {
    row_list : &'a [MenuRow<'a, D, S>],
    parent_id : Option<usize>
}

impl<'a, D : LcdDisplay, S> MenuPage<'a, D, S> {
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

/// A single row in the LCD menu, a row can have dynamic or static text and made interactive
pub struct MenuRow<'a, D : LcdDisplay, S> {
    row_type : RowType<'a, D, S>,
    /// Determines what should happen if the row gets selected, `None` if it is not selectable
    on_select : Option<SelectType<'a, D, S>>
}

impl<'a, D : LcdDisplay, S> MenuRow<'a, D, S> {
    /// Creates a new static text row
    pub const fn new_static(text : &'a [u8]) -> Self {
        Self {
            row_type: RowType::StaticText(text),
            on_select: None
        }
    }

    /// Creates a new dynamic text row
    /// 
    /// Text printing is fully left to the user, use the write function in menus like [LcdMenu::write_str], [LcdMenu::write_int] etc. to 
    /// print text to your screen
    pub const fn new_dynamic(func : fn(&mut LcdMenu<'a, D, S>) -> Result<(), D::Error>) -> Self {
        Self {
            row_type: RowType::DynamicText(func),
            on_select: None
        }
    }

    /* In-Line modifiers */
        /// Converts the row into a link back to the parent page, don't forget to define it 
        /// as `Some()` in the row constructor!
        pub const fn make_return(mut self) -> Self {
            self.on_select = Some(SelectType::Return);
            self
        }

        /// Converts the row into a link to the page with the given id `page_id` (page position in array)
        pub const fn make_link(mut self, page_id : usize) -> Self {
            self.on_select = Some(SelectType::Link(page_id));
            self
        }

        /// Converts the row to a button that executes the function `on_click` when selected, the row does not stay selected! 
        pub const fn make_button(mut self, on_click : fn(&mut LcdMenu<'a, D, S>)) -> Self {
            self.on_select = Some(SelectType::Button(on_click));
            self
        }

        /// Converts the row to an option which can be selected and will then be passed the `up` and `down` 
        /// events to your custom `on_up` and `on_down` functions given
        pub const fn make_option(mut self, on_up : fn(&mut LcdMenu<'a, D, S>), on_down : fn(&mut LcdMenu<'a, D, S>)) -> Self {
            self.on_select = Some(SelectType::Option(on_up, on_down));
            self
        }
    /**/

    /* Getters */
        /// Whether the row is selectable or not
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
    pub fn render(&self, menu : &mut LcdMenu<'a, D, S>, active : bool) -> Result<(), D::Error> {
        // Generates a specific prefix if the row is selectable
        if self.is_selectable() {
            if active {
                if matches!(self.on_select, Some(SelectType::Option(_, _))) & menu.row_is_selected {
                    menu.write_str(b"=>")?;      // Selected option prefix
                } else {
                    menu.write_str(b"> ")?;      // Currently active row
                }
                
            } else {
                menu.write_str(b"- ")?;          // General option prefix
            }   
        }

        match self.row_type {
            RowType::StaticText(text) => {
                menu.write_str(text)
            },
            RowType::DynamicText(func) => {
                func(menu)  // Writing is left to the caller
            }
        }
    }
}

/// Represents different kinds of rows that the menu can hold. Enables text to be statically defined or 
/// generated on rendering the row
pub enum RowType<'a, D : LcdDisplay, S> {
    /// A row of static text that is the same every time (general text)
    StaticText(&'a [u8]),
    /// Dynamic text is rendered when opening the page (Info that does not need to be updated)
    DynamicText(fn(&mut LcdMenu<'a, D, S>) -> Result<(), D::Error>)
}

/// Different types of selections the menu can hold
pub enum SelectType<'a, D : LcdDisplay, S> {
    /// A quick option to return to the parent page (don't forget to declare the `parent_id` field as `Some(...)` in the page struct!)
    Return,
    /// Link to the page with the given ID (page id is it's position in the page array)
    Link(usize),
    /// A "button" field that will execute the given function when selected
    Button(fn(&mut LcdMenu<'a, D, S>)),
    /// An option that can be selected and will then be passed the `up` and `down` events
    Option(fn(&mut LcdMenu<'a, D, S>), fn(&mut LcdMenu<'a, D, S>))
}