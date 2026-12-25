use rand::prelude::*;
use std::collections::{BTreeMap, HashMap};

use tiffin_core::{
    menu::mock::mock_menu,
    order::{
        helpers::order_display,
        mock::{mock_next_phase, mock_order},
    },
};

fn main() {
    let mut rng = rand::rng();
    let menu_items = mock_menu();

    println!("{:?}", menu_items);

    let mut orders = Vec::new();

    for _ in 1..rng.random_range(2..10) {
        orders.push(mock_order(&menu_items));
    }

    let mut order_progress = BTreeMap::new();
    for (id, order) in orders.iter_mut().enumerate() {
        order_display(&order);

        for count in 1..=5 {
            let next_phase = mock_next_phase();
            println!("-----");
            println!("Moving to next random stage {}", count);
            match order.next_stage(next_phase) {
                Ok(()) => {
                    println!("✅ {}", order.status());
                }
                Err(e) => {
                    println!("{e}")
                }
            }

            order_progress.insert(id + 1, order.clone());
        }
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

    for line in order_progress {
        println!("{:?}", line);
    }
}
