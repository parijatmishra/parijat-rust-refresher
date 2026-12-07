struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0)
    }
}

fn main() {
    let _a = Noisy("a");
    let _x = Noisy("x1");
    let _x = Noisy("x2"); // shadows: "x1" is hidden, not dropped
    {
        let _c = Noisy("c");
    } // prints "drop c"
    println!("{}", _x.0); // prints "x2"
} // prints "drop x2", "drop x1", "drop a"
