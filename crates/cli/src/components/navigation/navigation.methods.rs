use super::struct_def::{Navigation, Navigator, Page};

impl Navigator for Navigation {
    fn current_page(&self) -> Page {
        self.current_page
    }

    fn next_page(&mut self) {
        if let Some(pos) = self.pages.iter().position(|&p| p == self.current_page) {
            let next = (pos + 1) % self.pages.len();
            self.current_page = self.pages[next];
        }
    }

    fn previous_page(&mut self) {
        if let Some(pos) = self.pages.iter().position(|&p| p == self.current_page) {
            let prev = if pos == 0 {
                self.pages.len() - 1
            } else {
                pos - 1
            };
            self.current_page = self.pages[prev];
        }
    }

    fn go_to_page(&mut self, page: Page) {
        // Ensure the page actually exists in our list before switching
        if self.pages.contains(&page) {
            self.current_page = page;
        }
    }

    fn get_pages(&self) -> &[Page] {
        &self.pages
    }
}