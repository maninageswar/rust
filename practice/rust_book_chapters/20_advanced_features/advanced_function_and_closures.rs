// fn execute<F>(action: F)
// where
//     F: FnOnce(),
// {
//     action();
// }

// fn main() {
//     let name = String::from("Nathan");

//     let my_closure = move || {
//         println!("{name}");
//     };

//     execute(my_closure);
//     execute(my_closure);
// }

// fn execute<F>(action: F)
// where
//     F: Fn(),
// {
//     action();
// }

// fn main() {
//     let my_closure = || {
//         println!("Hello from closure!");
//     };

//     execute(my_closure);
//     execute(my_closure);
// }

fn add_one(x: i32) -> i32 {
    x + 1
}

fn do_twice(f: fn(i32) -> i32, arg: i32) -> i32 {
    f(arg) + f(arg)
}

fn main() {
    let answer = do_twice(add_one, 5);

    println!("The answer is: {answer}");
}