
// Make it work, don't modify `implicitly_ret_unit` !
fn main() {
    let _v: () = ();
    // println!("{}", _v);
    println!("{:?}", _v); // prints ()
    implicitly_ret_unit();
    assert_eq!(_v, implicitly_ret_unit());
    print!("OK")
}

fn implicitly_ret_unit() {
    println!("I will return a ()");
}