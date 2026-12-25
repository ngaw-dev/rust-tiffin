use crate::order::order::Order;

pub fn order_display(order: &Order) {
    println!("Menu item {}", order.item.title);
    println!("Price ${:.2} x {}", order.item.price(), order.quantity);
    println!("Including GST ${:.2}", order.total());
    println!(
        "After discount including GST ${:.2}",
        order.discounted_total()
    );

    println!("Current status {}", order.status());
}
