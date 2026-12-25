#[derive(Debug)]
pub struct MenuItem {
    pub title: String,
    pub price: u16,
}

impl MenuItem {
    pub fn price(&self) -> f32 {
        let price_in_cents: f32 = (self.price / 100) as f32;
        price_in_cents + ((self.price % 100) as f32)
    }
}
