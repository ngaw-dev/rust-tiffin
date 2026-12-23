use rand::prelude::*;
use std::io;

struct MenuItem {
    title: String,
    price: u16,
}

impl MenuItem {
    fn price(&self) -> f32 {
        let price_in_cents: f32 = (self.price / 100) as f32;
        price_in_cents + ((self.price % 100) as f32)
    }
}

struct Order<'a> {
    item: &'a MenuItem,
    quantity: u8,
    status: OrderStatus,
}

impl Order<'_> {
    fn total(&self) -> f32 {
        const GST: f32 = 1.15;

        let total: f32 = self.item.price() * GST;
        total * self.quantity as f32
    }

    fn discount(&self) -> u8 {
        let total = self.item.price * self.quantity as u16;
        match total {
            0..=2000 => 10,
            2001..=5000 => 20,
            _ => 33,
        }
    }

    fn discounted_total(&self) -> f32 {
        let discount_amount = self.discount() as f32 / 100.0 * self.total();
        self.total() - discount_amount
    }

    fn status(&self) -> String {
        match self.status {
            OrderStatus::Received | OrderStatus::Preparing => {
                String::from("Order received and preparing")
            }
            OrderStatus::OutForDelivery { driver } => {
                format!("Out for delivery with driver {}", driver)
            }
            OrderStatus::Delivered => String::from("Delivered"),
            OrderStatus::ReadyForPickup => String::from("Ready for pickup"),
            OrderStatus::Cancelled { ref reason } => format!("Returned: {reason}"),
        }
    }
}

enum OrderStatus {
    Received,
    Preparing,
    OutForDelivery { driver: u8 },
    Delivered,
    ReadyForPickup,
    Cancelled { reason: String },
}

fn main() {
    let store_open: bool = false;

    let item = MenuItem {
        title: String::from("Butter chicken"),
        price: 1800,
    };

    if !store_open {
        panic!("** Store is closed for today **");
    }

    println!("Menu item {}", item.title);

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

    let mut order = Order {
        item: &item,
        quantity: quantity,
        status: OrderStatus::Received,
    };

    println!("Price ${:.2} x {}", item.price(), quantity);
    println!("Including GST ${:.2}", order.total());

    println!(
        "After discount including GST ${:.2}",
        order.discounted_total()
    );

    println!("Current status {}", order.status());
    println!("-----");
    println!("Moving to next random stage");
    println!("-----");

    let mut rng = rand::rng(); // thread-local RNG in modern rand (0.9+/0.10+)
    match rng.random_range(1..=4) {
        1 => order.status = OrderStatus::Delivered,
        2 => order.status = OrderStatus::ReadyForPickup,
        3 => {
            order.status = OrderStatus::OutForDelivery {
                driver: rng.random_range(1..=10),
            }
        }
        4 => {
            order.status = OrderStatus::Cancelled {
                reason: String::from("Not at home"),
            }
        }
        _ => unreachable!("This won't be reached but match neds it"),
    }

    if let OrderStatus::Cancelled { reason } = &order.status {
        println!("Oh no parcel returned {}", reason)
    } else {
        println!("Order status update: {}", order.status());
    }
}
