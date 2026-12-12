fn main() {
    
    #[derive(Debug)]
    
    struct Person {
        name: String,
        on_holiday: bool,
    }
    // instance of type Person
    let person1 = Person {
        name: String::from("Ella"),
        on_holiday: true,
    };
    
    println!("{person1:?}");

}







