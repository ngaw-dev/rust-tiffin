use std::fmt::{self, Display, Formatter};
use crate::menu::MenuItem;

#[derive(Debug, Clone)]
pub struct Order<'a> {
    pub item: &'a MenuItem,
    pub quantity: u8,
    pub status: OrderStatus,
}

impl Order<'_> {
    pub fn total(&self) -> f32 {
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

    pub fn discounted_total(&self) -> f32 {
        let discount_amount = self.discount() as f32 / 100.0 * self.total();
        self.total() - discount_amount
    }

    pub fn status(&self) -> String {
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

    pub fn next_stage(&mut self, next: OrderStatus) -> Result<(), OrderError> {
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

    pub fn parse_quantity(&self) -> Result<(), OrderError> {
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
pub enum OrderStatus {
    Received,
    Preparing,
    OutForDelivery { driver: u8 },
    Delivered,
    ReadyForPickup,
    PickupDone,
    Cancelled { reason: String },
}

#[derive(Debug)]
pub enum OrderError {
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
