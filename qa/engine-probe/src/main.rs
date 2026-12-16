//! Emit the actual engine catalog, without substituting fixtures or canned data.
fn main() {
    println!("{}", statforge::list_methods());
}
