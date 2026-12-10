#![allow(unused)]
struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0)
    }
}
fn main() {
    let a = Noisy("a");
    drop(a); // `a`` dropped here
    println!("before end");
}
