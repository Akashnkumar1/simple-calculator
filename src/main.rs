fn main() {
    println!("Welcome to RustyBeer! Lets run your expression 🔬");
    println!("Please enter your expression:");
    let mut expression = String::new();
    std::io::stdin().read_line(&mut expression).expect("Failed to read inputs");

    let expression = expression.trim();

    let tokens : Vec<&str> = expression.split_whitespace().collect();

    if tokens.len() != 3 {
        println!("❌ Wrong number of arguments! Please enter 3 arguments only");
        return;
    }

    let num1: f64 = match tokens[0].parse(){
        Ok(num1) => num1,
        Err(_) => {
            println!("Invalid first Number");
            return;
        }

    };
    let num2: f64 = match tokens[2].parse(){
        Ok(num2) => num2,
        Err(_) => {
            println!("Invalid Second Number");
            return;
        }
    };
    let operator = tokens[1];

    let result = match operator {
        "+" => num1 + num2,
        "-" => num1 - num2,
        "*" => num1 * num2,
        "/" => num1 / num2,
        _ => {
            println!("❌ Invalid Operator. Use +, -, *, /.");
            return;
        }
    };

    println!("{:.2}", result);
}
