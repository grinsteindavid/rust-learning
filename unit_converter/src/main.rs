use std::io;

// 1. Define the conversion function
fn celsius_to_fahrenheit(c: f64) -> f64 {
    (c * 1.8) + 32.0
}

fn main() {
    println!("--- Temperature Converter ---");
    println!("Type 'exit' to quit.");

    loop {
        println!("Enter a temperature (e.g., 32):");

        // 1. Create a place to store the text
        let mut input_text = String::new();

        // 2. Get the text from the user
        io::stdin()
        .read_line(&mut input_text)
        .expect("Failed to read line");

        // Check if user wants to quit BEFORE parsing
        let trimmed_input = input_text.trim();
        if trimmed_input == "exit" {
            break;
        }
        
        // 3. Convert the text to a number
        let celsius: f64 = match trimmed_input.parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Invalid input. Please type a number or 'exit'.");
                continue;
            }
        };



        // 4. Convert the number to Fahrenheit
        let fahrenheit = celsius_to_fahrenheit(celsius);

        // 4. Print the result
        println!("{}°C is {}°F", celsius, fahrenheit);
    }
}
