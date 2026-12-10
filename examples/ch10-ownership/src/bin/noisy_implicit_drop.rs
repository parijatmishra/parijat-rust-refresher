#![allow(unused)]
struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0)
    }
}
fn main() {
    let a = Noisy("a");
    println!("before end");
} // `a` dropped here
