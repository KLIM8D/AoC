use std::io::{self,BufRead};
use std::fs::File;

const NUMBERS: [i16; 100] = {
    let mut arr = [0i16; 100];
    let mut i = 0;
    while i < 100 {
        arr[i] = i as i16;
        i += 1;
    }
    arr
};

fn main() -> io::Result<()> {
    let path = "input";
    let file = File::open(path)?;


    let reader = io::BufReader::new(file);
    let mut dial = 50;
    let mut password = 0;

    for line in reader.lines() {
        let (count, remainder) = match line { 
            Ok(line) => parse_line(line.as_str()),
            Err(e) => panic!("Err: {}", e)
        };

        println!("count: {} remainder: {}", count, remainder);
        dial += remainder;
        if (dial - remainder != 0) && (dial < 0 || dial > 100) {
            password += 1;
        }
       
        let len = NUMBERS.len() as i16;
        let idx = ((dial % len) + len) % len;

        dial = NUMBERS[idx as usize];
        println!("dial: {}", dial);
        if dial == 0 {
            password += 1;
        }

        password += count;

        println!();
    }

    println!("password: {}", password);

    Ok(())
}

fn parse_line(s: &str) -> (i16, i16) {
    let is_negative = match s.chars().next().unwrap() {
        'L' => true,
        'R' => false,
        _ => panic!("WRONG TURN ORDER: {}", s)
    };

    let number: i16 = match s[1..].parse::<i16>() {
        Ok(n) => n,
        Err(e) => panic!("Parse error: {} - {}", e, s)
    };

    let (count, remainder) = (number / 100, number % 100);

    if is_negative { (count, -remainder) } else { (count, remainder) }
}
