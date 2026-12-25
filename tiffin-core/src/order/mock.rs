use rand::prelude::*;

use crate::{Order, OrderStatus, menu::MenuItem};

pub fn mock_order(menu_items: &[MenuItem]) -> Order<'_> {
    let mut rng = rand::rng();

    loop {
        let rand = rng.random_range(0..20);
        let temp = Order {
            item: &menu_items[rng.random_range(0..menu_items.len())],
            quantity: rand,
            status: OrderStatus::Received,
        };
        match temp.parse_quantity() {
            Ok(()) => break temp,
            Err(e) => println!("{e}"),
        }
    }
}

pub fn mock_next_phase() -> OrderStatus {
    let mut rng = rand::rng();

    match rng.random_range(1..=7) {
        1 => OrderStatus::Delivered,
        2 => OrderStatus::ReadyForPickup,
        3 => OrderStatus::OutForDelivery {
            driver: rng.random_range(1..=10),
        },
        4 => OrderStatus::Cancelled {
            reason: String::from("Not at home"),
        },
        5 => OrderStatus::PickupDone,
        6 => OrderStatus::Preparing,
        7 => OrderStatus::Received,
        _ => unreachable!("This won't be reached but match neds it"),
    }
}
