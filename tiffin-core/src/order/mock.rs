use rand::prelude::*;

use crate::{Order, OrderStatus, menu::MenuItem};

pub fn mock_order(menu_items: &[MenuItem]) -> Order<'_> {
    let mut rng = rand::rng();

    loop {
        let rand = rng.random_range(0..20);
        let status = match rng.random_range(1..=2) {
            1 => OrderStatus::ReceivedDelivery,
            _ => OrderStatus::ReceivedPickup,
        };
        let temp = Order {
            item: &menu_items[rng.random_range(0..menu_items.len())],
            quantity: rand,
            status,
        };
        match temp.parse_quantity() {
            Ok(()) => break temp,
            Err(e) => println!("{e}"),
        }
    }
}

pub fn mock_next_phase() -> OrderStatus {
    let mut rng = rand::rng();

    match rng.random_range(1..=9) {
        1 => OrderStatus::Delivered,
        2 => OrderStatus::ReadyForPickup,
        3 => OrderStatus::OutForDelivery {
            driver: rng.random_range(1..=10),
        },
        4 => OrderStatus::Cancelled {
            reason: String::from("Not at home"),
        },
        5 => OrderStatus::PickupDone,
        6 => OrderStatus::PreparingDelivery,
        7 => OrderStatus::PreparingPickup,
        8 => OrderStatus::ReceivedDelivery,
        9 => OrderStatus::ReceivedPickup,
        _ => unreachable!("This won't be reached but match neds it"),
    }
}
