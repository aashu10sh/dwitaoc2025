use std::collections::HashSet;

pub fn day_1_solution() {
    let mut number = String::from("27611");

    while number.len() > 1 {
        let count: u32 = number
            .chars()
            .into_iter()
            .map(|c| c.to_digit(10).unwrap())
            .sum();

        number = count.to_string();
    }
    println!("solution is {}", number);
}

pub fn day_2_solution() {
    let string = String::from("ffxkVZQtqMnMcLR");
    let solution = string
        .to_lowercase()
        .chars()
        .collect::<Vec<_>>()
        .windows(2)
        .filter(|w| w[0] != w[1])
        .count();

    println!("solution is {}", solution);
}

pub fn day_3_solution() {
    let input = [139, 127, 130, 148, 158, 178, 195, 179, 197, 177, 187];
    let mut iter = input.iter();
    let mut smallest = iter.next().unwrap();
    let mut profit = 0;

    while let Some(value) = iter.next() {
        if value < smallest {
            smallest = value;
        }

        if value - smallest > profit {
            profit = value - *smallest;
        }
    }

    println!("solution is {}", profit);
}

pub fn day_4_solution() {
    let input = ["13","-6","-10","19","14","6","+","-5","C","20","C"];

    let mut stack: Vec<i64> = Vec::new();

    for character in input {
        if let Ok(number) = character.parse::<i64>() {
            stack.push(number);
        } else {
            match character {
                "D" => {
                    let last_element = stack.last().expect("must have an element");
                    let double = *last_element * 2;
                    stack.push(double);
                }
                "C" => {
                    let _ = stack.pop().expect("cannot remove from an empty list");
                }
                "+" => {
                    if stack.len() < 2 {
                        panic!("must have atleast two elements to pop");
                    }
                    let last = stack[stack.len() - 1];
                    let second_last = stack[stack.len() -2];
                    stack.push(last + second_last);
                }
                a => {
                    println!("{}",a);
                    panic!("not a valid input ")
                },
            }
        }
    }
    let answer: i64 = stack.iter().sum();
    println!("answer is {}", answer);
}

pub fn day_5_solution(){
    let input: u32 = 1337671203;
    let reversed: u32 = input.reverse_bits();
    println!("solution is {reversed}");
}

pub fn day_6_solution(){
    let input: [u32; 5] = [3,30,34,5,9];

    let mut n = input.iter().map(|n| {n.to_string()}).collect::<Vec<String>>();

    n.sort_by(|a,b|{
        let ab = format!("{}{}", a, b);
        let ba = format!("{}{}", b, a);
        ba.cmp(&ab)
    });

    let solution = n.join("");

    println!("solution is: {solution}");
}

pub fn day_7_solution() {
    let s = "TCATAGTAACAGAGTGGAGATCATAGTAACAGACGGGGAGAAGGGTCATAGTAACCGTCTCAATACCCCGAGACTCTAGT";
    
    if s.len() < 10 {
        return;
    }
    
    let mut seen: HashSet<String> = HashSet::new();
    let mut repeated: HashSet<String> = HashSet::new();
    
    for i in 0..=s.len() - 10 {
        let substring = s[i..i + 10].to_string();
        
        if seen.contains(&substring) {
            repeated.insert(substring);
        } else {
            seen.insert(substring);
        }
    }
    
    let mut result: Vec<String> = repeated.into_iter().collect();
    result.sort();

    println!("solution is: ");
    
    result.iter().for_each(|r|{
        print!("{r},");
    });
}