/*
    Rust ownership rules:
    1) Every value has an owner.
    2) Only one owner at a time.
    3) Value is dropped whwn owner goes out of scope.
*/

fn main() {
    let mut text = String::from("Hola");
    text = transfer(text);
    println!("{text}");

    borrow(&text);
    println!("{text}");


    // function that borrows reference so that ownership is not transferred.
    fn borrow(text: &String) {}

    fn transfer(text: String) -> String {
        text
    }
}
