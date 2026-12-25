#[derive(Debug)]
pub struct MenuItem {
    pub title: String,
    pub price: u16,
}

impl MenuItem {
    pub fn price(&self) -> f32 {
        self.price as f32 / 100.0
    }
}
