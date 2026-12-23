use std::io;

fn main() {
    let store_open: bool = true;

    let item = "Butter chicken";
    let price: u16 = 1800;

    if store_open {
        println!("Menu item {}", item);

        let quantity: u8 = loop {
            println!("Quantity: ");
            let mut value = String::new();
            io::stdin()
                .read_line(&mut value)
                .expect("Could not read input value");
            match value.trim().parse() {
                Ok(n) => break n,
                Err(_) => println!("Please enter whole number"),
            }
        };

        let mut total = calculate_total(price, quantity);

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

fn calculate_total(price: u16, quantity: u8) -> f32 {
    const GST: f32 = 1.15;

    let total: f32 = (price as f32 * GST) / 100.0;
    total * quantity as f32 // mut not required for total as this only reads total
}
