use std::io;

// 1. Define the conversion function
fn celsius_to_fahrenheit(c: f64) -> f64 {
    (c * 1.8) + 32.0
}

fn main() {
    println!("Enter a temperature (e.g., 32):");

    // 1. Create a place to store the text
    let mut input_text = String::new();

    // 2. Get the text from the user
    io::stdin()
    .read_line(&mut input_text)
    .expect("Failed to read line");
    
    // 3. Convert the text to a number
    let celsius: f64 = input_text
    .trim()
    .parse()
    .expect("Please type a number!");

    // 4. Convert the number to Fahrenheit
    let fahrenheit = celsius_to_fahrenheit(celsius);

    // 4. Print the result
    println!("{}°C is {}°F", celsius, fahrenheit);
}
