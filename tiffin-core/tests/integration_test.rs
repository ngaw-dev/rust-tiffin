use tiffin_core::{MenuItem, Order, OrderStatus};

#[cfg(test)]
mod tests {
    use tiffin_core::OrderError;

use super::*;

    #[test]
    fn check_discount() {
        let item = MenuItem {
            title: String::from("Butter chicken"),
            price: 1000,
        };

        let order = Order {
            item: &item,
            quantity: 1,
            status: OrderStatus::ReceivedDelivery,
        };

        assert_eq!(order.discount(), 10);
        assert_ne!(
            order.discounted_total(),
            9.00,
            "Discount total should include gst"
        );
        assert_eq!(order.discounted_total(), 10.35);
    }

    fn test_item() -> MenuItem {
        MenuItem {
            title: String::from("Butter chicken"),
            price: 1000,
        }
    }

    fn test_order(item: &MenuItem, status: OrderStatus) -> Order<'_> {
        Order {
            item,
            quantity: 1,
            status,
        }
    }

    #[test]
    fn delivery_flow() -> Result<(), OrderError> {
        let item = test_item();
        let mut order = test_order(&item, OrderStatus::ReceivedDelivery);

        order.next_stage(OrderStatus::PreparingDelivery)?;
        assert_eq!(order.status, OrderStatus::PreparingDelivery);

        order.next_stage(OrderStatus::OutForDelivery { driver: 1 })?;
        assert_eq!(order.status, OrderStatus::OutForDelivery { driver: 1 });

        order.next_stage(OrderStatus::Delivered)?;
        assert_eq!(order.status, OrderStatus::Delivered);

        Ok(())
    }

    #[test]
    fn pickup_flow() -> Result<(), OrderError> {
        let item = test_item();
        let mut order = test_order(&item, OrderStatus::ReceivedPickup);

        order.next_stage(OrderStatus::PreparingPickup)?;
        assert_eq!(order.status, OrderStatus::PreparingPickup);

        order.next_stage(OrderStatus::ReadyForPickup)?;
        assert_eq!(order.status, OrderStatus::ReadyForPickup);

        order.next_stage(OrderStatus::PickupDone)?;
        assert_eq!(order.status, OrderStatus::PickupDone);

        Ok(())
    }

    #[test]
    fn cancellation_allowed() {
        let active_states = [
            OrderStatus::ReceivedDelivery,
            OrderStatus::ReceivedPickup,
            OrderStatus::PreparingDelivery,
            OrderStatus::PreparingPickup,
            OrderStatus::OutForDelivery { driver: 7 },
            OrderStatus::ReadyForPickup,
        ];

        for status in active_states {
            let item = test_item();
            let mut order = test_order(&item, status.clone());

            let result = order.next_stage(OrderStatus::Cancelled {
                reason: String::from("Customer changed their mind"),
            });

            assert_eq!(result, Ok(()), "Cancellation should be allowed from {status:?}");
            assert_eq!(
                order.status,
                OrderStatus::Cancelled {
                    reason: String::from("Customer changed their mind")
                }
            );
        }
    }

    #[test]
    fn cancellation_rejected_from_terminal_states() {
        let terminal_states = [
            OrderStatus::Delivered,
            OrderStatus::PickupDone,
            OrderStatus::Cancelled {
                reason: String::from("Already cancelled"),
            },
        ];

        for status in terminal_states {
            let item = test_item();
            let mut order = test_order(&item, status.clone());

            let result = order.next_stage(OrderStatus::Cancelled {
                reason: String::from("Too late"),
            });

            assert_eq!(
                result,
                Err(OrderError::WrongTransition {
                    from: status.clone(),
                    to: OrderStatus::Cancelled {
                        reason: String::from("Too late")
                    }
                }),
                "Cancellation should be rejected from {status:?}"
            );
            assert_eq!(order.status, status);
        }
    }

    #[test]
    fn invalid_transitions_rejected() {
        // Skipping stages in the delivery flow
        let item = test_item();
        let mut order = test_order(&item, OrderStatus::ReceivedDelivery);

        let result = order.next_stage(OrderStatus::Delivered);
        assert_eq!(
            result,
            Err(OrderError::WrongTransition {
                from: OrderStatus::ReceivedDelivery,
                to: OrderStatus::Delivered,
            })
        );
        assert_eq!(order.status, OrderStatus::ReceivedDelivery);

        // Moving out of a terminal state
        let mut delivered = test_order(&item, OrderStatus::Delivered);
        let result = delivered.next_stage(OrderStatus::PreparingDelivery);
        assert_eq!(
            result,
            Err(OrderError::WrongTransition {
                from: OrderStatus::Delivered,
                to: OrderStatus::PreparingDelivery,
            })
        );

        // Crossing between delivery and pickup flows
        let mut preparing_delivery = test_order(&item, OrderStatus::PreparingDelivery);
        let result = preparing_delivery.next_stage(OrderStatus::PreparingPickup);
        assert_eq!(
            result,
            Err(OrderError::WrongTransition {
                from: OrderStatus::PreparingDelivery,
                to: OrderStatus::PreparingPickup,
            })
        );
    }

    #[test]
    fn parse_quantity_test() {
        let item = test_item();

        // Valid quantities: 1..=10
        for qty in 1..=10u8 {
            let mut order = test_order(&item, OrderStatus::ReceivedDelivery);
            order.quantity = qty;
            assert_eq!(order.parse_quantity(), Ok(()), "Quantity {qty} should be valid");
        }

        // Zero quantity is rejected
        let mut zero = test_order(&item, OrderStatus::ReceivedDelivery);
        zero.quantity = 0;
        assert_eq!(zero.parse_quantity(), Err(OrderError::ZeroQuantity));

        // Quantities above the max are rejected
        for qty in [11u8, 25, 255] {
            let mut order = test_order(&item, OrderStatus::ReceivedDelivery);
            order.quantity = qty;
            assert_eq!(
                order.parse_quantity(),
                Err(OrderError::MaxQuantity { qty }),
                "Quantity {qty} should be rejected"
            );
        }
    }

    #[test]
    fn menu_item_price_conversion() {
        // Round dollar amounts
        let item = MenuItem {
            title: String::from("Butter chicken"),
            price: 1000,
        };
        assert_eq!(item.price(), 10.00);

        // Non-round cents: the leftover cents must not be treated as dollars
        let item = MenuItem {
            title: String::from("Samosa"),
            price: 1050,
        };
        assert_eq!(item.price(), 10.50);

        let item = MenuItem {
            title: String::from("Naan"),
            price: 349,
        };
        assert_eq!(item.price(), 3.49);

        let item = MenuItem {
            title: String::from("Chai"),
            price: 75,
        };
        assert_eq!(item.price(), 0.75);

        let item = MenuItem {
            title: String::from("Free sample"),
            price: 0,
        };
        assert_eq!(item.price(), 0.00);
    }

    #[test]
    fn discount_tier_boundaries() {
        // Tier boundaries are 2000..=2000 -> 10%, 2001..=5000 -> 20%, 5001+ -> 33%
        let cases = [
            (1u8, 1000u16, 10u8),   // 1000
            (1, 2000, 10),          // top of the first tier
            (1, 2001, 20),          // bottom of the second tier
            (1, 5000, 20),          // top of the second tier
            (1, 5001, 33),          // bottom of the third tier
            (2, 2000, 20),          // 4000 via quantity: second tier
            (3, 2000, 33),          // 6000 via quantity: third tier
            (10, 500, 20),          // 5000 via quantity: top of the second tier
        ];

        for (quantity, price, expected) in cases {
            let item = MenuItem {
                title: String::from("Boundary item"),
                price,
            };
            let order = test_order(&item, OrderStatus::ReceivedDelivery);
            let mut order = order;
            order.quantity = quantity;

            assert_eq!(
                order.discount(),
                expected,
                "Price {price} x {quantity} should give {expected}% discount"
            );
        }
    }

    #[test]
    fn total_scales_with_quantity() {
        let item = MenuItem {
            title: String::from("Butter chicken"),
            price: 1000,
        };

        let mut order = test_order(&item, OrderStatus::ReceivedDelivery);
        assert_eq!(order.total(), 10.00 * 1.15);

        order.quantity = 3;
        assert_eq!(order.total(), 10.00 * 1.15 * 3.0);

        order.quantity = 10;
        assert_eq!(order.total(), 10.00 * 1.15 * 10.0);
    }

    #[test]
    fn discounted_total_per_tier() {
        let cases = [
            // (price, quantity, expected discount tier)
            (1000u16, 1u8),   // 10% tier
            (3000, 1),        // 20% tier
            (8000, 1),        // 33% tier
        ];

        for (price, quantity) in cases {
            let item = MenuItem {
                title: String::from("Tier item"),
                price,
            };
            let mut order = test_order(&item, OrderStatus::ReceivedDelivery);
            order.quantity = quantity;

            let expected = order.total() - (order.discount() as f32 / 100.0 * order.total());
            assert_eq!(
                order.discounted_total(),
                expected,
                "Discounted total should apply {}% for price {price} x {quantity}",
                order.discount()
            );
        }
    }

    #[test]
    fn status_display_strings() {
        let item = test_item();

        let cases = [
            (OrderStatus::ReceivedDelivery, String::from("Delivery order received")),
            (OrderStatus::ReceivedPickup, String::from("Pickup order received")),
            (OrderStatus::PreparingDelivery, String::from("Preparing for delivery")),
            (OrderStatus::PreparingPickup, String::from("Preparing for pickup")),
            (OrderStatus::OutForDelivery { driver: 5 }, String::from("Out for delivery with driver 5")),
            (OrderStatus::Delivered, String::from("Delivered")),
            (OrderStatus::ReadyForPickup, String::from("Ready for pickup")),
            (OrderStatus::PickupDone, String::from("Pickup done")),
            (
                OrderStatus::Cancelled {
                    reason: String::from("Not at home"),
                },
                String::from("Returned: Not at home"),
            ),
        ];

        for (status, expected) in cases {
            let order = test_order(&item, status);
            assert_eq!(order.status(), expected);
        }
    }
}
