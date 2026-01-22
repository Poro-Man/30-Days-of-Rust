use std::io;
fn main() {
    println!("Hello, world!");

    // if statements

    let number = 6;

    if number % 4 == 0 {
        println!("number is divisible by 4");
    } else if number % 3 == 0 {
        println!("number is divisible by 3");
    } else if number % 2 == 0 {
        println!("number is divisible by 2");
    } else {
        println!("number is not divisible by 4, 3, or 2");
    }

    // loops
    let mut count = 0;
    loop {
        count += 1;
        if count == 15 {
            println!("count is {}", count);
            break;
        }
    }

    // while
    let mut count_2 = 0;
    while count_2 <= 15 {
        count_2 += 1;
        println!("count_2 is {}", count_2);
    }

    // for

    for count_3 in 1..=15 {
        println!("count_3 is {}", count_3);
    }

    // match
    let number = 6;
    match number {
        1 => println!("number is 1"),
        2 => println!("number is 2"),
        3 => println!("number is 3"),
        4 => println!("number is 4"),
        5 => println!("number is 5"),
        _ => println!("number is not 1, 2, 3, 4, or 5"),
    }

    // Hands on Challenge



    // else if check
    println!("Enter a number:");
    let mut input_1 = String::new();
    io::stdin()
        .read_line(&mut input_1)
        .expect("Failed to read line");
    let num_in: i32 = input_1.trim().parse().unwrap();
    if num_in % 2 == 0 {
        println!("{} is even", num_in);
    } else {
        println!("{} is odd", num_in);
    }

    // Loop check
    let mut num_2 = 0;
    loop {
        println!("{}", num_2);
        num_2 += 1;
        if num_2 > 5 {
            break;
        }
    }

    // while check
    println!("Enter a number:");
    let mut input_2 = String::new();
    io::stdin()
        .read_line(&mut input_2)
        .expect("Failed to read line");
    let n: i32 = input_2.trim().parse().unwrap();
    let mut factorial = 1;
    let mut i = n;
    while i > 1 {
        factorial *= i;
        i -= 1;
    }
    println!("Factorial of {} is {}", n, factorial);
}
