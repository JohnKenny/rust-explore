#[derive(Debug)]
struct Person {
    name: String,
    id: i32,
    on_holiday: bool,
}

// 3D point.
#[derive(Debug)]
struct Point(f64, f64, f64);

fn main() {
    // instance of struct type Person
    let person1 = Person {
        name: String::from("Ella"),
        id: 32,
        on_holiday: true,
    };

    let person2 = Person {
        name: String::from("Jemma"),
        id: 35,
        // struct update syntax: fills in value(s) from person1.
        ..person1
    };

    let name: String = String::from("Rin");

    let person3 = Person {
        name,
        id: 39,
        on_holiday: false,
    };

    println!("{person1:?}");
    println!("{person2:?}");
    println!("{person3:?}");

    // empty struct
    #[derive(Debug)]
    struct Monitor;
    let monitor = Monitor;
    println!("{monitor:?}");

    let point1 = Point(3.1, 4.6, 5.5);
    println!("{point1:?}");

    display(&person2);
    display_point(&point1);
}

fn display(person: &Person) {
    println!(
        "Name: {}, id: {}, on holiday: {}",
        person.name, person.id, person.on_holiday
    );
}

fn display_point(point: &Point) {
    println!("{}, {}, {}", point.0, point.1, point.2);
}
