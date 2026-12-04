use std::io::Write;


// make an enum for the supported units
enum Units {Celsius, Fahrenheit, Kelvins}
// make one struct to store
struct Temperature{
    base_value:f64,
    base_unit: Units,
    target_unit:Units
}

impl Temperature{
    // ..to_celsius(base_unit, base_value)
    fn to_celsius(&self) -> f64{
        // converts any supported unit to celsius
        match self.base_unit {
            Units::Celsius => self.base_value,
            Units::Fahrenheit => (self.base_value - 32.0) * 5.0 / 9.0,
            Units::Kelvins => self.base_value - 273.15
        }
    }
    // ..from_celsius(base_value, target_unit)
    fn from_celsius(&self, celsius:f64) -> f64{
        match self.target_unit {
            // outputs any given units from celsus
            Units::Celsius => celsius,
            Units::Fahrenheit => celsius * 9.0 / 5.0 + 32.0,
            Units::Kelvins => celsius + 273.15
        }
    }
}

fn main(){
    // ask for base value
    print!("Enter base value ");
    std::io::stdout().flush().unwrap();
    let mut base_value_str = String::new();
    std::io::stdin().read_line(&mut base_value_str).expect("Failed to read");
    // user input is captured as string
    let base_value:f64 = base_value_str.trim().parse::<f64>().unwrap();

    // ask for base unit
    show_supported_units();
    print!("Enter base unit. Base unit should match given supported units. ");
    std::io::stdout().flush().unwrap();
    let mut base_unit:String = String::new();
    std::io::stdin().read_line(&mut base_unit).expect("Failed to read");
    // convert user base unit to Units
    let formatted_base_unit:Units = to_units(&base_unit.trim());

    // ask for target unit
    show_supported_units();
    print!("Enter target unit \n");
    std::io::stdout().flush().unwrap();
    let mut target_unit:String = String::new();
    std::io::stdin().read_line(&mut target_unit).expect("Failed to read");

    // convert user target unit to Units
    let formatted_target_unit:Units = to_units(&target_unit.trim());

    // match target unit to the enum 
    match formatted_target_unit {
        Units::Celsius => print!("Celsius"),
        Units::Fahrenheit => print!("Fahrenheit"),
        Units::Kelvins => print!("Kelvins")

    }

    let result:f64 = convert(base_value, formatted_base_unit, formatted_target_unit);
    println!("Result: {result}");
    std::io::stdout().flush().unwrap();
}

fn convert(base_value:f64, base_unit:Units, target_unit:Units) -> f64{
    // create the temp struct in here
    let temp:Temperature = Temperature{
        base_value : base_value,
        base_unit : base_unit,
        target_unit : target_unit
    };
    // do the appropriate convertion
    // print the result
    // to convert any temp , normalized it to celsius first
    let celsius:f64 = temp.to_celsius();
    // then convert that normalized celsius to target temp
    let target_temp:f64 = temp.from_celsius(celsius);

    return target_temp;
}

fn to_units(unit:&str) -> Units{

    match unit {
        "1" => Units::Celsius,
        "2" => Units::Fahrenheit,
        "3" => Units::Kelvins,
        _ => Units::Celsius
    }
}

fn show_supported_units() {
    let units: [&str; 3] = ["Celsius", "Fahrenheit", "Kelvins"];

    println!("Supported units:");

    for (i, unit) in units.iter().enumerate() {
        println!("{}. {}", i + 1, unit);
    }
}