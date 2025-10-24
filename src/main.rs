use std::{env, time::Instant};

use rand::Rng;

fn generate_random_numbers(random_numbers: &mut Vec<usize>, number: usize) {
    let mut rng = rand::rng();
    for _ in 0..number {
        random_numbers.push(rng.random_range(0..100));
    }
}

// fn display_numbers(message: &str, numbers: &Vec<usize>) {
//     print!("{}", message);
//     for n in numbers {
//         print!("{} ", n);
//     }
//     println!()
// }

fn selection_sort(numbers: &mut Vec<usize>) {
    let length = numbers.len();
    for i in 0..length {
        for j in i + 1..length {
            if numbers[i] > numbers[j] {
                let temp = numbers[i];
                numbers[i] = numbers[j];
                numbers[j] = temp;
            }
        }
    }
}

fn bubble_sort(numbers: &mut Vec<usize>) {
    let length = numbers.len();
    for i in 0..length {
        for j in 0..length - i - 1 {
            if numbers[j] > numbers[j + 1] {
                let temp = numbers[j];
                numbers[j] = numbers[j + 1];
                numbers[j + 1] = temp;
            }
        }
    }
}

fn insert_sort(numbers: &mut Vec<usize>) {
    let length = numbers.len();
    for i in 1..length {
        let key = numbers[i];
        let mut j = i;
        while j > 0 && key < numbers[j - 1] {
            numbers[j] = numbers[j - 1];
            j -= 1;
        }
        numbers[j] = key
    }
}

fn merge_sort(numbers: &mut Vec<usize>) {
    let length = numbers.len();
    merge_sort_recursive(numbers, 0, length - 1);
}

fn merge_sort_recursive(numbers: &mut Vec<usize>, left: usize, right: usize) {
    if left < right {
        let mid = (left + right) / 2;
        merge_sort_recursive(numbers, left, mid);
        merge_sort_recursive(numbers, mid + 1, right);
        merge_sort_algorithm(numbers, left, mid, right);
    }
}

fn merge_sort_algorithm(numbers: &mut Vec<usize>, left: usize, mid: usize, right: usize) {
    // println!("left: {}, mid: {}, right: {}", left, mid, right);
    let left_size = mid - left + 1;
    let right_size = right - mid;

    let left_vector = numbers[left..=mid].to_vec();
    let right_vector = numbers[mid + 1..=right].to_vec();

    let mut k = left;
    let mut i = 0;
    let mut j = 0;

    while i < left_size && j < right_size {
        if left_vector[i] <= right_vector[j] {
            numbers[k] = left_vector[i];
            i += 1;
        } else {
            numbers[k] = right_vector[j];
            j += 1;
        }
        k += 1;
    }

    while i < left_size {
        numbers[k] = left_vector[i];
        i += 1;
        k += 1;
    }

    while j < right_size {
        numbers[k] = right_vector[j];
        j += 1;
        k += 1;
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        println!("./program <number_of_numbers>");
        return;
    }
    let numbers_to_generate;
    match args[1].parse::<usize>() {
        Ok(value) => numbers_to_generate = value,
        _ => {
            println!("Value should be a number!!!!");
            return;
        }
    }

    let mut random_numbers: Vec<usize> = vec![];
    generate_random_numbers(&mut random_numbers, numbers_to_generate);
    // display_numbers("Random numbers:       ", &random_numbers);

    let mut now = Instant::now();
    let mut selection_numbers = random_numbers.clone();
    selection_sort(&mut selection_numbers);
    println!("Selection sort: {:?}", now.elapsed());
    // display_numbers("After selection sort: ", &selection_numbers);
    
    now = Instant::now();
    let mut bubble_numbers = random_numbers.clone();
    bubble_sort(&mut bubble_numbers);
    println!("Bubble sort: {:?}", now.elapsed());
    // display_numbers("After bubble sort:    ", &bubble_numbers);
    
    now = Instant::now();
    let mut insert_numbers = random_numbers.clone();
    insert_sort(&mut insert_numbers);
    println!("Insert sort: {:?}", now.elapsed());
    // display_numbers("After insert sort:    ", &insert_numbers);
    
    now = Instant::now();
    let mut merge_numbers = random_numbers.clone();
    merge_sort(&mut merge_numbers);
    println!("Merge sort: {:?}", now.elapsed());
    // display_numbers("After merge sort:     ", &merge_numbers);
}
