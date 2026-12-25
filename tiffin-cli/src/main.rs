use rand::prelude::*;
use std::collections::{BTreeMap, HashMap};
use std::io;
use tiffin_core::{Order, OrderStatus};

use tiffin_core::{
    MenuItem,
    menu::mock::mock_menu,
    order::{
        helpers::order_display,
        mock::{mock_next_phase, mock_order},
    },
};

fn display_menu(items: &[MenuItem]) {
    for (id, item) in items.iter().enumerate() {
        println!("{}. {} — ${:.2}", id + 1, item.title, item.price());
    }
}

fn main() {
    let menu_items = mock_menu();

    display_menu(&menu_items);

    let selection: u8 = loop {
        println!("Select item to order (0 to exit): ");
        let mut value = String::new();
        io::stdin()
            .read_line(&mut value)
            .expect("Could not read input value");
        match value.trim().parse() {
            Ok(n) if n == 0 || (1..=menu_items.len() as u8).contains(&n) => break n,
            Ok(_) => println!("⚠️ Please select between 0 and {}", menu_items.len()),
            Err(_) => println!("⛔ Please enter whole number"),
        }
    };

    let quantity: u8 = loop {
        println!("Quantity: ");
        let mut value = String::new();
        io::stdin()
            .read_line(&mut value)
            .expect("Could not read input value");
        match value.trim().parse() {
            Ok(n) if n > 1 && n <= 10 => break n,
            Ok(_) => println!("⚠️ Please select between 1 to 10"),
            Err(_) => println!("⛔ Please enter whole number"),
        }
    };

    let mut order = Vec::new();
    order.push(Order {
        item: &menu_items[(selection - 1) as usize],
        quantity: quantity,
        status: OrderStatus::Received,
    });

    order_display(&order[0]);
}
