use std::env;
use std::collections::HashMap;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <file_path>", args[0]);
        std::process::exit(1);
    }
    let file_path = &args[1];
    let file_content = std::fs::read_to_string(file_path).expect("Failed to read the file");
    let instructions = file_content.lines().collect::<Vec<&str>>().to_instructions();

    let shovel_location = find_shovel(instructions);
    println!("[PART 1] SHOVEL at {:?}", shovel_location);
}

#[derive(Debug, PartialEq, Eq)]
struct Coordinate {
    x: isize,
    y: isize,
}

#[derive(Debug, PartialEq, Eq)]
enum Instruction {
    At(Coordinate),
    From(Coordinate, String),
    Between(String, String)
}

impl Instruction {
    pub fn from_line(line: &str) -> Self {
        panic!("not implemented");
    }
}

trait ToInstructions {
    fn to_instructions(self) -> HashMap<String, Instruction>;
}

trait GetInstructionOrder {
    fn get_instruction_order(&self) -> Vec<&str>;
}

impl GetInstructionOrder for HashMap<String, Instruction> {
    fn get_instruction_order(&self) -> Vec<&str> {
        panic!("not_implemented_yet");
    }
}

impl Coordinate {
    pub fn new(x: isize, y: isize) -> Self {
        Self {
            x,
            y
        }
    }
}

impl ToInstructions for Vec<&str> {
    fn to_instructions(self) -> HashMap<String, Instruction> {
        panic!("not implemented");
    }
}

fn find_shovel(instructions: HashMap<String, Instruction>) -> Coordinate {
    panic!("not implemented")
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn to_instructions() {
        let lines = vec!(
            "A is at 10606,13707",
            "B is +17,-161 from A",
            "C is -91,+60 from D",
            "E is at 10379,13888",
            "G is +0,-0 from H",
            "SHOVEL is between F and C",
            "F is at 9960,13817",
            "D is between E and B",
        );
        let mut expected = HashMap::new();
        expected.insert("A".to_string(), Instruction::At(Coordinate::new(10606,13707)));
        expected.insert("B".to_string(), Instruction::From(Coordinate::new(17,-161), "A".to_string()));
        expected.insert("C".to_string(), Instruction::From(Coordinate::new(-91,60), "D".to_string()));
        expected.insert("E".to_string(), Instruction::At(Coordinate::new(10379,13888)));
        expected.insert("G".to_string(), Instruction::From(Coordinate::new(0,0), "H".to_string()));
        expected.insert("SHOVEL".to_string(), Instruction::Between("F".to_string(), "C".to_string()));
        expected.insert("F".to_string(), Instruction::At(Coordinate::new(9960,13817)));
        expected.insert("D".to_string(), Instruction::Between("E".to_string(), "B".to_string()));

        let result = lines.to_instructions();
        assert_eq!(expected, result);
    }

    #[test]
    fn find_shovel_test() {
        let instructions = vec!(
            "A is at 10606,13707",
            "B is +17,-161 from A",
            "C is -91,+60 from D",
            "E is at 10379,13888",
            "G is +0,-0 from H",
            "SHOVEL is between F and C",
            "F is at 9960,13817",
            "D is between E and B",
        ).to_instructions();
        let expected = Coordinate::new(10185,13797);
        let result = find_shovel(instructions);
        assert_eq!(expected, result);
    }

    #[test]
    fn find_instruction_order() {
        let instructions = vec!(
            "A is at 10606,13707",
            "B is +17,-161 from A",
            "C is -91,+60 from D",
            "E is at 10379,13888",
            "G is +0,-0 from H",
            "SHOVEL is between F and C",
            "F is at 9960,13817",
            "D is between E and B",
        ).to_instructions();
        let expected = vec!(
            "A",
            "B",
            "E",
            "D",
            "C",
            "F",
            "SHOVEL",
        );
        let result = instructions.get_instruction_order();
        assert_eq!(expected, result);
    }
}
