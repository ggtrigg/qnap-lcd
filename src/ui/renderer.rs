use crate::display::Display;

pub struct Renderer {
    display: Display,
}

impl Renderer {
    pub fn new(display: Display) -> Self {
        Renderer { display }
    }

    pub fn render(&mut self, row0: &str, row1: &str) {
        let formatted_row0 = self.format_row(row0);
        let formatted_row1 = self.format_row(row1);
        
        self.display.write(0, &formatted_row0).ok();
        self.display.write(1, &formatted_row1).ok();
    }

    fn format_row(&self, text: &str) -> String {
        text.chars()
            .chain(std::iter::repeat(' '))
            .take(16)
            .collect::<String>()
    }
}
