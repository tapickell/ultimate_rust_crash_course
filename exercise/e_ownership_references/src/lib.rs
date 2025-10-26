pub fn inspect(arg: &String) {
    if arg.ends_with("s") {
        println!("{}, may be plural", arg);
    } else {
        println!("{}, may be singular", arg);
    }
}

pub fn change(arg: &mut String) {
    if !arg.ends_with("s") { arg.push_str("s"); }
}

pub fn eat(arg: String) -> bool {
    arg.starts_with("b") && arg.contains("a")
}

pub fn add(x: &i32, y: &i32) -> i32 {
    *x + *y
}
