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
        panic!("not implemented yet");
    }
}

struct Microwave {
    display: String,
    button_set: Vec<Button>
}

impl Microwave {
    pub fn init(button_set: Vec<Button>) -> Self {
        Self {
            display: String::from("0"),
            button_set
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
            _ => panic!("unexpected button content")
        }
    }

    // slice in format [x] where x is the expe
    fn from_slice(slice: &str) -> Self {
        panic!("not implemented")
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
