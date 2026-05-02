#![no_std]

use core::cell::Cell;

/* Submodules */
#[cfg(test)]
mod test;
/**/

/// A no-std, zero-allocations interactive LCD-Menu
pub struct LcdMenu<'a, S, const C : usize, const R : usize> {
    base_page : &'a MenuPage<'a, S, C, R>,
    current_page : &'a MenuPage<'a, S, C, R>,
    
    pub state : S
}

// Helper implementation
impl<'a, const C : usize, const R : usize> LcdMenu<'a, (), C, R> {
    /// Creates a new LCD-Menu without a state using the base page and the display specified
    pub fn new(base_page : &'a MenuPage<'a, (), C, R>) -> Self {
        Self::new_with_state(base_page, ())
    }
}

impl<'a, S, const C : usize, const R : usize> LcdMenu<'a, S, C, R> {
    /// Creates a new menu with a given state using the base page and the display specified
    pub fn new_with_state(base_page : &'a MenuPage<'a, S, C, R>, state : S) -> Self {
        Self {
            current_page: base_page,
            base_page,

            state
        }
    }

    /// Updates the current page and readies it for use
    pub fn goto_page(&mut self, page : &'a MenuPage<'a, S, C, R>) {
        self.current_page = page;
        self.current_page.current_row_id.set(0);
        self.update();
    }

    /// Updates the current page to the base page and readies it for use
    pub fn goto_base_page(&mut self) {
        self.goto_page(self.base_page);
    }

    /// Updates the display to match the current selections etc.
    pub fn update(&mut self) {
        self.current_page.render(self);
        // TODO: Implement update
    }

    /* Base actions */
        /// Triggers an `up` action in the currently selected element or moves the page up
        pub fn up(&mut self) {
            self.current_page.up(self);
            self.update();
        }

        /// Selects / Deselects the current element
        pub fn select(&mut self) {
            self.current_page.select(self);
            self.update();
        }

        /// Triggers a `down` action in the currently selected element or moves the page down
        pub fn down(&mut self) {
            self.current_page.select(self);
            self.update();
        }
    /**/ 
}

pub struct MenuPage<'a, S, const C : usize, const R : usize> {
    row_list : &'a [MenuRow<'a, S, C, R>],
    current_row_id : Cell<usize>
}

impl<'a, S, const C : usize, const R : usize> MenuPage<'a, S, C, R> {
    pub fn new(row_list : &'a [MenuRow<'a, S, C, R>]) -> Self {
        // Logic requires always an active row, so having no rows is not an option!
        if row_list.len() == 0 {
            panic!("Row list length cannot be zero!");
        }

        Self {
            row_list,
            current_row_id: Cell::new(0)
        }
    }

    /* References */
        /// Returns a reference to the currently active row
        pub fn current_row(&self) -> &MenuRow<'a, S, C, R> {
            &self.row_list[self.current_row_id.get()]
        }
    /**/

    /* Base actions */
        /// Triggers an `up` action in the currently selected element or moves the page up  
        pub fn up(&self, menu : &mut LcdMenu<'a, S, C, R>) {
            // Check if the current row is selected, passing the action to it if that's the case
            let row_ref = self.current_row();
            if row_ref.is_selected() {
                row_ref.up(menu);
                return;
            } 

            // Set the current row index to one lower or go to end if 0
            self.current_row_id.update(|v| {
                if v == 0 {
                    self.row_list.len() - 1
                } else {
                    v - 1
                }
            });
        }

        /// Selects / Deselects the current element
        pub fn select(&self, menu : &mut LcdMenu<'a, S, C, R>) {
            // Select always gets passed to the element, which then decides how to handle it
            self.current_row().select(menu);
        }

        /// Triggers a `down` action in the currently selected element or moves the page down
        pub fn down(&self, menu : &mut LcdMenu<'a, S, C, R>) {
            // Check if the current row is selected, passing the action to it if that's the case
            let row_ref = self.current_row();
            if row_ref.is_selected() {
                row_ref.up(menu);
                return;
            } 

            self.current_row_id.update(|v| {
                // Set the current row index to one higher or to 0 if on end
                if v == (self.row_list.len() - 1) {
                    0
                } else {
                    v + 1
                }
            });
        }
    /**/ 

    /// Renders the current configuration to the display
    pub fn render(&self, menu : &mut LcdMenu<'a, S, C, R>) {
        
        // TODO: Implement render
    }
}

pub struct MenuRow<'a, S, const C : usize, const R : usize> {
    row_type : RowType<'a, S, C, R>,
    
    // Selection
    on_select : Option<SelectType<'a, S, C, R>>,
    selected : Cell<bool>
}

impl<'a, S, const C : usize, const R : usize> MenuRow<'a, S, C, R> {
    pub const fn new_static(text : &'a str) -> Self {
        Self {
            row_type: RowType::StaticText(text),

            on_select: None,
            selected: Cell::new(false)
        }
    }

    pub fn is_selected(&self) -> bool {
        self.selected.get()
    }

    /* Base actions */
        /// Triggers an `up` action in the element
        pub fn up(&self, menu : &mut LcdMenu<'a, S, C, R>) {
            if let Some(SelectType::Option(on_up, _)) = self.on_select {
                on_up(menu)
            } else {
                // Make sure the element is not selected, as it cannot be
                self.selected.set(false); 
            }
        }

        /// Triggers a `select` action in the element
        pub fn select(&self, menu : &mut LcdMenu<'a, S, C, R>) {
            match self.on_select {
                Some(SelectType::Link(page)) => {
                    menu.goto_page(page);       // Go to the linked page
                },
                Some(SelectType::Button(on_click)) => {
                    on_click(menu);     // Click the button
                },
                Some(SelectType::Option(_, _)) => {
                    self.selected.update(|v| !v);   // Select / Deselect the option
                }
                _ => { }    // Not selectable
            };
        }

        /// Triggers a `down` action in the element
        pub fn down(&self, menu : &mut LcdMenu<'a, S, C, R>) {
            if let Some(SelectType::Option(_, on_down)) = self.on_select {
                on_down(menu)
            } else {
                // Make sure the element is not selected, as it cannot be
                self.selected.set(false); 
            }
        }
    /**/ 

    pub fn render(&self, menu : &mut LcdMenu<'a, S, C, R>) {
        // TODO: Implement render
    }
}

pub enum RowType<'a, S, const C : usize, const R : usize> {
    StaticText(&'a str),
    DynamicText(fn(&MenuRow<'a, S, C, R>, &mut LcdMenu<'a, S, C, R>))
}

pub enum SelectType<'a, S, const C : usize, const R : usize> {
    Link(&'a MenuPage<'a, S, C, R>),
    Button(fn(&mut LcdMenu<'a, S, C, R>)),
    Option(fn(&mut LcdMenu<'a, S, C, R>), fn(&mut LcdMenu<'a, S, C, R>))
}