#![allow(unused)]
pub mod front_of_house {
    pub mod hosting {
        pub fn seat_at_table() {
            add_to_waitlist();
        }
        fn add_to_waitlist() {}
        pub fn take_order(breakfast: crate::back_of_house::Breakfast) {}
    }
    pub mod serving {
        pub(crate) fn serve_order() {}
        fn take_payment() {}
    }
}
mod back_of_house {
    pub struct Breakfast {
        pub toast: String,
        seasonal_fruits: String,
    }
    fn cook_order() {}
    fn fix_incorrect_order() {
        // local closure shadows module function
        let cook_order = || println!("Cooking...");
        self::cook_order(); // calls back_of_house::cook_order
        super::front_of_house::serving::serve_order();
    }
    pub fn current_breakfast(toast: &str) -> Breakfast {
        Breakfast {
            toast: String::from(toast),
            seasonal_fruits: String::from("peaches"),
        }
    }
}
pub use back_of_house::{Breakfast, current_breakfast};
fn eat_at_restaurant() {
    // Absolute path
    crate::front_of_house::hosting::seat_at_table();
    // Relative path
    front_of_house::hosting::seat_at_table();
    // crate::front_of_house::hosting::add_to_waitlist(); // ERROR

    let mut breakfast: Breakfast = current_breakfast("wholemeal");
    breakfast.toast = String::from("wheat");
    // breakfast.seasonal_fruits = String::from("apples"); // ERROR
    front_of_house::hosting::take_order(breakfast);
}
