use crate::menu::menu::MenuItem;

pub fn mock_menu() -> Vec<MenuItem> {
    vec![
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
    ]
}
