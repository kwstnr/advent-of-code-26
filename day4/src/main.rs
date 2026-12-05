use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <file_path>", args[0]);
        std::process::exit(1);
    }
    let file_path = &args[1];
    let file_content = std::fs::read_to_string(file_path).expect("Failed to read the file");
    let instructions: Vec<Vec<Instruction>> = file_content.lines().map(Instruction::from_line).collect();

    // Part 1
    let total_minimum_number_of_instructions: usize = instructions.into_iter().map(ToNumberOfInstructions::to_minimum_number_of_instructions).sum();
    println!("[PART 1] result {:?}", total_minimum_number_of_instructions);
}

#[derive(Debug, Clone, PartialEq, Eq)]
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

trait ToNumberOfInstructions {
    fn to_minimum_number_of_instructions(self) -> usize;
}

impl ToNumberOfInstructions for Vec<Instruction> {
    fn to_minimum_number_of_instructions(self) -> usize {
        println!("original: {:?}", self);
        for repetition_length in 1..self.len() {
            println!("looking at repetition_length {:?}", repetition_length);
            let mut needed_instructions_and_normalized_positions: Vec<(usize, Instruction)> = self
                .clone()
                .into_iter()
                .enumerate()
                .filter(|(_index, instruction)| *instruction != Instruction::Unknown)
                .map(|(index, instruction)| (index+1, instruction))
                .map(|(position, instruction)| (position % repetition_length, instruction))
                .collect();
            needed_instructions_and_normalized_positions.sort_by_key(|(position, _instruction)| *position);
            println!("needed_instructions_and_normalized_positions {:?}", needed_instructions_and_normalized_positions);
            if has_pair_with_other_index(&needed_instructions_and_normalized_positions) {
                println!("doesn't fit");
                continue;
            }

            println!("FOUND");
            return repetition_length;
        }
        println!("Returning length {:?}", self.len());
        self.len()
    }
}

fn has_pair_with_other_index(indexes: &[(usize, Instruction)]) -> bool {
    if indexes.len() <= 1 {
        return false;
    }
    let (first_index, first_instruction) = match indexes.first() {
        Some(index) => index,
        None => panic!("unexpected empty vector")
    };
    let rest = indexes[1..].to_vec();
    let has_match = rest.iter().find(|(index, instruction)| (first_instruction == instruction && first_index != index) || (index == first_index && instruction != first_instruction)).is_some();
    if has_match {
        return has_match;
    }

    has_pair_with_other_index(&rest)
}

#[cfg(test)]
mod test {
    use super::*;

    // Part 1
    #[test]
    fn get_minimum_number_of_instructions_1() {
        let instructions = Instruction::from_line("?rv");
        let expected = 2;
        let result = instructions.to_minimum_number_of_instructions();
        assert_eq!(expected, result);
    }

    #[test]
    fn get_minimum_number_of_instructions_2() {
        let instructions = Instruction::from_line("o??v???y");
        let expected = 5;
        let result = instructions.to_minimum_number_of_instructions();
        assert_eq!(expected, result);
    }

    #[test]
    fn get_minimum_number_of_instructions_3() {
        let instructions = Instruction::from_line("??bg?v??");
        let expected = 4;
        let result = instructions.to_minimum_number_of_instructions();
        assert_eq!(expected, result);
    }

    #[test]
    fn get_minimum_number_of_instructions_4() {
        let instructions = Instruction::from_line("??b?????");
        let expected = 1;
        let result = instructions.to_minimum_number_of_instructions();
        assert_eq!(expected, result);
    }

    #[test]
    fn get_minimum_number_of_instructions_5() {
        let instructions = Instruction::from_line("???");
        let expected = 1;
        let result = instructions.to_minimum_number_of_instructions();
        assert_eq!(expected, result);
    }

    #[test]
    fn get_minimum_number_of_instructions_6() {
        let instructions = Instruction::from_line("?roygbv");
        let expected = 6;
        let result = instructions.to_minimum_number_of_instructions();
        assert_eq!(expected, result);
    }
}
