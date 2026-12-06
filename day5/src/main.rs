use std::env;
use std::collections::HashSet;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <file_path>", args[0]);
        std::process::exit(1);
    }
    let file_path = &args[1];
    let file_content = std::fs::read_to_string(file_path).expect("Failed to read the file");
    let mut microwave = file_content.to_microwave();
    let result = microwave.get_sum_of_every_number_reachable_in_at_most_three_button_presses();
    println!("[PART 1] {:?}", result);

    let result = microwave.get_sum_of_every_number_reachable();
    println!("[PART 2] {:?}", result);
}

trait ToMicrowave {
    fn to_microwave(self) -> Microwave;
}

impl ToMicrowave for &str {
    fn to_microwave(self) -> Microwave {
        let content = self.trim();
        let split = content.split(' ');
        let button_set: Vec<Button> = split.map(Button::from_slice).collect();
        Microwave::init(button_set)
    }
}

struct Microwave {
    button_set: Vec<Button>,
}

impl Microwave {
    pub fn init(button_set: Vec<Button>) -> Self {
        Self {
            button_set,
        }
    }

    pub fn get_sum_of_every_number_reachable_in_at_most_three_button_presses(&mut self) -> usize {
        let mut seen_values: HashSet<usize> = HashSet::new();
        seen_values.insert(0);
        let mut values_seen_in_previous_round: HashSet<usize> = seen_values.clone();
        for _ in 0..3 {
            let values_seen_in_previous_round_inner = values_seen_in_previous_round.clone();
            values_seen_in_previous_round.clear();
            for seen_value in values_seen_in_previous_round_inner {
                self.button_set.iter().for_each(|button| {
                    let new_value = button.apply(seen_value);
                    if seen_values.insert(new_value) {
                        values_seen_in_previous_round.insert(new_value);
                    }
                })
            }
        }
        seen_values.iter().sum()
    }

    pub fn get_sum_of_every_number_reachable(&mut self) -> usize {
        let mut seen_values: HashSet<usize> = HashSet::new();
        seen_values.insert(0);
        let mut new_value_discovered = true;
        let mut values_seen_in_previous_round = seen_values.clone();

        while new_value_discovered {
            let values_seen_in_previous_round_inner = values_seen_in_previous_round.clone();
            values_seen_in_previous_round.clear();
            let mut new_value_discovered_inner = false;
            for seen_value in values_seen_in_previous_round_inner {
                self.button_set.iter().for_each(|button| {
                    let new_value = button.apply(seen_value);
                    if seen_values.insert(new_value) {
                        values_seen_in_previous_round.insert(new_value);
                        new_value_discovered_inner = true;
                    }
                })
            }
            new_value_discovered = new_value_discovered_inner;
        }

        seen_values.iter().sum()
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace
}

impl Button {
    // where content is the content between the braces
    fn from_content(content: &str) -> Self {
        match content {
            "bksp" => Button::Backspace,
            "oct" => Button::Octal,
            num if num.starts_with('*') => Button::Multiply(num.replace('*', "").parse().expect("Number expected")),
            num if num.starts_with('/') => Button::Divide(num.replace('/', "").parse().expect("Number expected")),
            replace if replace.contains('-') => {
                let cleaned = replace.replace("->", " ");
                let numbers: Vec<usize> = cleaned.split(' ').map(|num| num.parse().expect("Number expected")).collect();
                if numbers.len() != 2 {
                    panic!("unexpected amount of numbers in replace content");
                }
                Button::Replace(numbers[0], numbers[1])
            },
            num => num
                .parse::<usize>()
                .map(Button::Append)
                .expect("unexpected button content"),
        }
    }

    // slice in format [x] where x is the expe
    pub fn from_slice(slice: &str) -> Self {
        let stripped_slice = slice.replace(['[', ']'], "");
        Self::from_content(&stripped_slice)
    }

    pub fn apply(&self, value: usize) -> usize {
        let result = match self {
            Self::Append(num) if value == 0 => *num,
            Self::Append(num) => value * 10 + num,
            Self::Multiply(num) => value * num,
            Self::Divide(num) => value / num,
            Self::Replace(a, b) => value.to_string().replace(&a.to_string(), &b.to_string()).parse().expect("Something weird happened"),
            Self::Octal => format!("{value:o}")
                .parse::<usize>()
                .expect("octal display does not fit in usize"),
            Self::Backspace => value / 10
        };

        if result / 10000 > 0 {
            return value;
        }
        result
    }
}

#[cfg(test)]
mod test {
    use super::*;

    // to_microwave
    #[test]
    pub fn to_microwave_1() {
        let input = "[oct] [1->9] [*9] [*5] [/3] [6] [bksp] [9] [0->2]";
        let expected_button_set = vec!(
            Button::Octal,
            Button::Replace(1, 9),
            Button::Multiply(9),
            Button::Multiply(5),
            Button::Divide(3),
            Button::Append(6),
            Button::Backspace,
            Button::Append(9),
            Button::Replace(0, 2)
        );
        let microwave = input.to_microwave();
        assert_eq!(expected_button_set, microwave.button_set);
    }

    #[test]
    pub fn to_microwave_2() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let expected_button_set = vec!(
            Button::Append(9),
            Button::Multiply(9),
            Button::Divide(2),
            Button::Replace(1, 9),
            Button::Octal,
            Button::Backspace,
        );
        let microwave = input.to_microwave();
        assert_eq!(expected_button_set, microwave.button_set);
    }

    // Button::apply
    #[test]
    fn apply_append_1() {
        let value: usize = 0;
        let button = Button::Append(5);
        let expected: usize = 5;
        let result = button.apply(value);
        assert_eq!(expected, result);
    }

    #[test]
    fn apply_append_2() {
        let value: usize = 5;
        let button = Button::Append(5);
        let expected: usize = 55;
        let result = button.apply(value);
        assert_eq!(expected, result);
    }

    #[test]
    fn apply_append_3() {
        let value: usize = 9000;
        let button = Button::Append(5);
        let expected: usize = 9000;
        let result = button.apply(value);
        assert_eq!(expected, result);
    }

    #[test]
    fn apply_multiply_1() {
        let value: usize = 0;
        let button = Button::Multiply(5);
        let expected: usize = 0;
        let result = button.apply(value);
        assert_eq!(expected, result);
    }

    #[test]
    fn apply_multiply_2() {
        let value: usize = 5;
        let button = Button::Multiply(5);
        let expected: usize = 25;
        let result = button.apply(value);
        assert_eq!(expected, result);
    }

    #[test]
    fn apply_multiply_3() {
        let value: usize = 4096;
        let button = Button::Multiply(2);
        let expected: usize = 8192;
        let result = button.apply(value);
        assert_eq!(expected, result);
    }

    #[test]
    fn apply_multiply_4() {
        let value: usize = 8192;
        let button = Button::Multiply(2);
        let expected: usize = 8192;
        let result = button.apply(value);
        assert_eq!(expected, result);
    }

    #[test]
    fn apply_divide_1() {
        let value: usize = 0;
        let button = Button::Divide(5);
        let expected: usize = 0;
        let result = button.apply(value);
        assert_eq!(expected, result);
    }

    #[test]
    fn apply_divide_2() {
        let value: usize = 25;
        let button = Button::Divide(5);
        let expected: usize = 5;
        let result = button.apply(value);
        assert_eq!(expected, result);
    }

    #[test]
    fn apply_divide_3() {
        let value: usize = 7;
        let button = Button::Divide(3);
        let expected: usize = 2;
        let result = button.apply(value);
        assert_eq!(expected, result);
    }

    #[test]
    fn apply_replace_1() {
        let value: usize = 101;
        let button = Button::Replace(1, 8);
        let expected: usize = 808;
        let result = button.apply(value);
        assert_eq!(expected, result);
    }

    #[test]
    fn apply_replace_2() {
        let value: usize = 0;
        let button = Button::Replace(0, 8);
        let expected: usize = 8;
        let result = button.apply(value);
        assert_eq!(expected, result);
    }

    #[test]
    fn apply_replace_3() {
        let value: usize = 808;
        let button = Button::Replace(8, 0);
        let expected: usize = 0;
        let result = button.apply(value);
        assert_eq!(expected, result);
    }

    #[test]
    fn apply_octal_1() {
        let value: usize = 123;
        let button = Button::Octal;
        let expected: usize = 173;
        let result = button.apply(value);
        assert_eq!(expected, result);
    }

    #[test]
    fn apply_octal_2() {
        let value: usize = 173;
        let button = Button::Octal;
        let expected: usize = 255;
        let result = button.apply(value);
        assert_eq!(expected, result);
    }

    #[test]
    fn apply_backspace_1() {
        let value: usize = 0;
        let button = Button::Backspace;
        let expected: usize = 0;
        let result = button.apply(value);
        assert_eq!(expected, result);
    }

    #[test]
    fn apply_backspace_2() {
        let value: usize = 5;
        let button = Button::Backspace;
        let expected: usize = 0;
        let result = button.apply(value);
        assert_eq!(expected, result);
    }

    #[test]
    fn apply_backspace_3() {
        let value: usize = 15;
        let button = Button::Backspace;
        let expected: usize = 1;
        let result = button.apply(value);
        assert_eq!(expected, result);
    }

    #[test]
    fn apply_backspace_4() {
        let value: usize = 1567;
        let button = Button::Backspace;
        let expected: usize = 156;
        let result = button.apply(value);
        assert_eq!(expected, result);
    }

    // get_sum_of_every_number_reachable_in_at_most_three_button_presses
    #[test]
    fn get_sum_test_part_1() {
        let instruction_set = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let mut microwave = instruction_set.to_microwave();
        let expected = 4268;
        let result = microwave.get_sum_of_every_number_reachable_in_at_most_three_button_presses();
        assert_eq!(expected, result);
    }

    // get_sum_of_every_number_reachable
    #[test]
    fn get_sum_test_part_2() {
        let instruction_set = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let mut microwave = instruction_set.to_microwave();
        let expected = 35332647;
        let result = microwave.get_sum_of_every_number_reachable();
        assert_eq!(expected, result);
    }
}
