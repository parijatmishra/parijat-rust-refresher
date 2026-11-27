#![allow(unused)]
pub mod front_of_house {
    pub mod hosting {
        pub fn seat_at_table() {
            add_to_waitlist();
        }
        fn add_to_waitlist() {}
        pub fn take_order(breakfast: super::super::back_of_house::Breakfast) {}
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
        cook_order();
        self::cook_order();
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
    let mut breakfast = current_breakfast("wholemeal");
    breakfast.toast = String::from("wheat");

    crate::front_of_house::hosting::seat_at_table();
    front_of_house::hosting::seat_at_table();

    front_of_house::hosting::take_order(breakfast);
}
