use rand::Rng;

fn generate_random_numbers(random_numbers: &mut Vec<usize>) {
    let mut rng = rand::rng();
    for _ in 0..20 {
        random_numbers.push(rng.random_range(0..100));
    }
}

fn display_numbers(message: &str, numbers: &Vec<usize>) {
    print!("{}", message);
    for n in numbers{
        print!("{} ", n);
    }
    println!()
}

fn selection_sort(numbers: &mut Vec<usize>) {
    let length = numbers.len();
    for i in 0..length {
        for j in i+1..length {
            if numbers[i] > numbers[j] {
                let temp = numbers[i];
                numbers[i] = numbers[j];
                numbers[j] = temp;
            }
        }
    }
}

fn bubble_sort(numbers: &mut Vec<usize>){
    let length = numbers.len();
    for i in 0..length{
        for j in 0..length-i-1{
            if numbers[j] > numbers[j+1]{
                let temp = numbers[j];
                numbers[j] = numbers[j+1];
                numbers[j+1] = temp;
            }
        }
    }
}

fn main() {
    let mut random_numbers: Vec<usize> = vec![];
    generate_random_numbers(&mut random_numbers);
    display_numbers("Random numbers:       ",&random_numbers);

    let mut selection_numbers = random_numbers.clone();
    selection_sort(&mut selection_numbers);
    display_numbers("After selection sort: ", &selection_numbers);
    
    
    let mut bubble_numbers = random_numbers.clone();
    bubble_sort(&mut bubble_numbers);
    display_numbers("After bubble sort:    ", &bubble_numbers);
}
