use rand::prelude::*;
use std::{
    collections::{BTreeMap, HashMap},
    fmt::{self, Display, Formatter},
};

#[derive(Debug)]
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

#[derive(Debug, Clone)]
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
            OrderStatus::PickupDone => String::from("Pickup done"),
            OrderStatus::Cancelled { ref reason } => format!("Returned: {reason}"),
        }
    }

    fn next_stage(&mut self, next: OrderStatus) -> Result<(), OrderError> {
        match (&self.status, &next) {
            (OrderStatus::Received, OrderStatus::OutForDelivery { .. }) => {}
            (OrderStatus::OutForDelivery { .. }, OrderStatus::Delivered) => {}
            (OrderStatus::ReadyForPickup, OrderStatus::PickupDone) => {}
            (OrderStatus::Received, OrderStatus::Delivered) => {}
            (OrderStatus::Received, OrderStatus::Cancelled { .. }) => {}
            (OrderStatus::OutForDelivery { .. }, OrderStatus::Cancelled { .. }) => {}
            (OrderStatus::ReadyForPickup, OrderStatus::Cancelled { .. }) => {}
            _ => {
                return Err(OrderError::WrongTransition {
                    from: self.status.clone(),
                    to: next,
                });
            }
        }
        self.status = next;
        Ok(())
    }

    fn parse_quantity(&self) -> Result<(), OrderError> {
        if self.quantity <= 0 {
            return Err(OrderError::ZeroQuantity);
        }

        if self.quantity > 10 {
            return Err(OrderError::MaxQuantity {
                qty: (self.quantity),
            });
        }

        Ok(())
    }
}

#[derive(Debug, Clone)]
enum OrderStatus {
    Received,
    Preparing,
    OutForDelivery { driver: u8 },
    Delivered,
    ReadyForPickup,
    PickupDone,
    Cancelled { reason: String },
}

#[derive(Debug)]
enum OrderError {
    ZeroQuantity,
    MaxQuantity { qty: u8 },
    WrongTransition { from: OrderStatus, to: OrderStatus },
}

impl Display for OrderError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            OrderError::ZeroQuantity => write!(f, "⚠️ Min 1 quantity required"),
            OrderError::MaxQuantity { qty } => {
                write!(f, "⚠️ Max allowed 10, input value {}", qty)
            }
            OrderError::WrongTransition { from, to } => {
                write!(f, "ERR ⛔: Cannot move from {:?} to {:?}", from, to)
            }
        }
    }
}

fn main() {
    let mut rng = rand::rng(); // thread-local RNG in modern rand (0.9+/0.10+)

    let store_open: bool = true;

    if !store_open {
        panic!("** Store is closed for today **");
    }

    let menu_items = vec![
        MenuItem {
            title: String::from("Butter chicken"),
            price: 1800,
        },
        MenuItem {
            title: String::from("Paneer butter masala"),
            price: 1500,
        },
        MenuItem {
            title: String::from("Lamb curry"),
            price: 2100,
        },
    ];

    let mut orders = Vec::new();

    for _ in 1..rng.random_range(2..10) {
        let order = loop {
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
        };
        orders.push(order);
    }

    // To preserve the sequence of order progression
    let mut order_progress = BTreeMap::new();

    for (id, order) in orders.iter_mut().enumerate() {
        println!("Menu item {}", order.item.title);
        println!("Price ${:.2} x {}", order.item.price(), order.quantity);
        println!("Including GST ${:.2}", order.total());
        println!(
            "After discount including GST ${:.2}",
            order.discounted_total()
        );

        println!("Current status {}", order.status());

        for count in 1..=5 {
            let next_phase = match rng.random_range(1..=7) {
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
            };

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
        }

        if let OrderStatus::Cancelled { reason } = &order.status {
            println!("Oh no parcel returned {}", reason)
        } else {
            println!("Order status update: {}", order.status());
        }

        order_progress.insert(id + 1, order.clone());
    }

    let mut group = HashMap::new();
    for order in &orders {
        *group.entry(&order.item.title).or_insert(0) += 1;
    }
    println!("{group:?}");

    for (item, val) in group {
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
