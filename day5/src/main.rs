use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <file_path>", args[0]);
        std::process::exit(1);
    }
    let file_path = &args[1];
    let file_content = std::fs::read_to_string(file_path).expect("Failed to read the file");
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
    display: usize,
    button_set: Vec<Button>,
    is_octal: bool
}

impl Microwave {
    pub fn init(button_set: Vec<Button>) -> Self {
        Self {
            display: 0,
            button_set,
            is_octal: false
        }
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
}
