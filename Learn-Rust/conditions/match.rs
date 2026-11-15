fn main(){
    let day = 4;

    match day {
        1 => println!("Monday"),
        2 => println!("Tuesday"),
        3 => println!("Wednesday"),
        4 => println!("Thursday"),
        5 => println!("Friday"),
        6 => println!("Saturday"),
        7 => println!("Sunday"),
        _ => println!("Invalid day."),
    }

    /* We can match multiple values at once using the "| (OR)" operator */
    let day = 6;

      match day {
        1 | 2 | 3 | 4 | 5 => println!("Weekday"),
        6 | 7 => println!("Weekend"),
        _ => println!("Invalid day"),
      }

      /* If we need to return an value form match simply add varible to match as below */
      let day = 4;

       let result = match day {
         1 => "Monday",
         2 => "Tuesday",
         3 => "Wednesday",
         4 => "Thursday",
         5 => "Friday",
         6 => "Saturday",
         7 => "Sunday",
         _ => "Invalid day.",
       };

       println!("{}", result);
}
