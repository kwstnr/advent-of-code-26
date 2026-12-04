fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <file_path>", args[0]);
        std::process::exit(1);
    }
    let file_path = &args[1];
    let file_content = std::fs::read_to_string(file_path).expect("Failed to read the file");
}

enum Instruction {
    Unknown,
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet
}

impl Instruction {
    pub fn from_char(char: char) -> Self {
        match char {
            '?' => Self::Unknown,
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => panic!("unknown char")
        }
    }
    pub fn from_line(line: &str) -> Vec<Self> {
        line.chars().map(Self::from_char).collect()
    }
}

fn get_minimum_number_of_instructions(partial_instruction: Vec<Instruction>) -> usize {
    0
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn get_minimum_number_of_instructions_1() {
        let instruction = Instruction::from_line("?rv");
        let expected = 2;
        let result = get_minimum_number_of_instructions(instruction);
        assert_eq!(expected, result);
    }

    #[test]
    fn get_minimum_number_of_instructions_2() {
        let instruction = Instruction::from_line("o??v???y");
        let expected = 5;
        let result = get_minimum_number_of_instructions(instruction);
        assert_eq!(expected, result);
    }

    #[test]
    fn get_minimum_number_of_instructions_3() {
        let instruction = Instruction::from_line("??bg?v??");
        let expected = 4;
        let result = get_minimum_number_of_instructions(instruction);
        assert_eq!(expected, result);
    }

    #[test]
    fn get_minimum_number_of_instructions_4() {
        let instruction = Instruction::from_line("??b?????");
        let expected = 1;
        let result = get_minimum_number_of_instructions(instruction);
        assert_eq!(expected, result);
    }

    #[test]
    fn get_minimum_number_of_instructions_5() {
        let instruction = Instruction::from_line("???");
        let expected = 1;
        let result = get_minimum_number_of_instructions(instruction);
        assert_eq!(expected, result);
    }
}
