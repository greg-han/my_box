
use std::ops::Deref;

impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

//Here, Box is a tuple struct
struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(x: T) -> MyBox<T> {
        MyBox(x)
    }

}

//Notice that this is a reference (string slice)
fn hello(name: &str) {
    println!("Hello, {name}!");
}

fn main() {
    let x = 5;
    let y = MyBox::new(x);

    assert_eq!(5, x);
    //this works because of the deref trait
    //this is really *(y.deref())
    assert_eq!(5, *y);

    //Rust has automatic deref coercion built in.
    //converts &String to &str because String impl's Deref trait
    //only works on functions and methods
    //without deref trait, would be: hello(&(*m)[..])
    let m = MyBox::new(String::from("Rust"));
    hello(&m);
}
