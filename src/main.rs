fn main() {
    const GST: f32 = 1.15;
    let store_open: bool = true;

    let item = "Butter chicken";
    let price: u16 = 1800;
    let mut total: f32 = (price as f32 * GST) / 100.0;

    if store_open {
        let quantity: u8 = 2;
        total *= quantity as f32;

        println!("Menu item {}", item);
        println!("Price ${:.2} x {}", price as f32 / 100.0, quantity);
        println!("Including GST ${:.2}", total);

        let discount = match total {
            10.00..19.99 => 10,
            20.00..59.99 => 20,
            _ => 0, // no discount
        };
        if discount > 0 {
            total -= total * discount as f32 / 100.0;
            println!("After discount including GST ${:.2}", total);
        }
    } else {
        println!("Store is closed for today");
    }
}
