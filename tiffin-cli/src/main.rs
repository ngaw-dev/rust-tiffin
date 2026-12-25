use std::{collections::HashMap, io};

use tiffin_core::{
    MenuItem, Order, OrderStatus, menu::mock::mock_menu, order::helpers::order_display,
};

fn display_menu(items: &[MenuItem]) {
    for (id, item) in items.iter().enumerate() {
        println!("{}. {} — ${:.2}", id + 1, item.title, item.price());
    }
}

fn main() {
    let menu_items = mock_menu();
    let mut orders: Vec<Order> = Vec::new();

    loop {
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

        if selection == 0 {
            println!("Bye! Total orders: {}", orders.len());
            break;
        }

        let quantity: u8 = loop {
            println!("Quantity: ");
            let mut value = String::new();
            io::stdin()
                .read_line(&mut value)
                .expect("Could not read input value");
            match value.trim().parse() {
                Ok(n) if (1..=10).contains(&n) => break n,
                Ok(_) => println!("⚠️ Please select between 1 to 10"),
                Err(_) => println!("⛔ Please enter whole number"),
            }
        };

        let fulfillment: u8 = loop {
            println!("Delivery or pickup? (1 = delivery, 2 = pickup): ");
            let mut value = String::new();
            io::stdin()
                .read_line(&mut value)
                .expect("Could not read input value");
            match value.trim().parse() {
                Ok(n) if (1..=2).contains(&n) => break n,
                Ok(_) => println!("⚠️ Please select between 1 to 2"),
                Err(_) => println!("⛔ Please enter whole number"),
            }
        };

        let status = if fulfillment == 1 {
            OrderStatus::ReceivedDelivery
        } else {
            OrderStatus::ReceivedPickup
        };

        let order = Order {
            item: &menu_items[(selection - 1) as usize],
            quantity,
            status,
        };

        order_display(&order);
        orders.push(order);
    }

    let mut group = HashMap::new();
    for order in &orders {
        *group.entry(&order.item.title).or_insert(0) += 1;
    }
    println!("{group:?}");

    for (item, _) in group {
        let total: f32 = orders
            .iter()
            .filter(|order| order.item.title == item.as_str())
            .map(|order| order.discounted_total())
            .sum();

        println!("Order total for {} is ${:.2}", item, total);
    }

    let order_group: HashMap<String, i32> =
        orders
            .iter()
            .map(|order| order.status())
            .fold(HashMap::new(), |mut map, status| {
                *map.entry(status).or_insert(0) += 1;
                map
            });
    println!("{order_group:?}");
}
