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
    let mut instructions = file_content.lines().collect::<Vec<&str>>().to_instructions();

    let shovel_location = find_shovel(&mut instructions);
    println!("[PART 1] SHOVEL at {:?}", shovel_location);
}

#[derive(Debug, PartialEq, Eq, Clone)]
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
    pub fn from_line(line: &str) -> (&str, Self) {
        let splitted_line: Vec<_> = line.split(" is ").collect();
        let id = splitted_line.first().expect("id not found");
        let instruction: Instruction = match splitted_line.get(1).expect("instruction not found") {
            instruction if instruction.starts_with("at") => {
                let coordinates = instruction
                    .split(' ')
                    .nth(1)
                    .expect("coordinates not found");
                Self::At(Coordinate::from_str(coordinates))
            },
            instruction if instruction.starts_with("between") => {
                let mut split = instruction.split(' ');
                Self::Between(split.nth(1).expect("between A not found").to_string(), split.nth(1).expect("between B not found").to_string())
            },
            instruction if instruction.contains("from") => {
                let mut split = instruction.split(" from ");
                Self::From(Coordinate::from_str(split.nth(0).expect("coordinates not found")), split.nth(0).expect("from not found").to_string())
            },
            _ => {
                panic!("unexpected instruction");
            }
        };

        (id, instruction)
    }
}

trait ToInstructions {
    fn to_instructions(self) -> HashMap<String, Instruction>;
}

trait GetInstructionOrder {
    fn get_instruction_order(&self, initial_id: String) -> Vec<String>;
}

impl GetInstructionOrder for HashMap<String, Instruction> {
    fn get_instruction_order(&self, initial_id: String) -> Vec<String> {
        let mut stack = Vec::new();

        if let Some(instruction) = self.get(&initial_id) {
            match instruction {
                Instruction::At(_) => {},
                Instruction::From(_, id) => {
                    stack.extend(self.get_instruction_order(id.to_string()))
                },
                Instruction::Between(first, second) => {
                    stack.extend(self.get_instruction_order(second.to_string()));
                    stack.extend(self.get_instruction_order(first.to_string()));
                }
            }
        }

        stack.push(initial_id);
        stack
    }
}

impl Coordinate {
    pub fn new(x: isize, y: isize) -> Self {
        Self {
            x,
            y
        }
    }

    pub fn from_str(str: &str) -> Self {
        let split: Vec<&str> = str.split(',').collect();
        Self {
            x: split[0].parse().expect("num could not be parsed"),
            y: split[1].parse().expect("num could not be parsed"),
        }
    }
}

impl ToInstructions for Vec<&str> {
    fn to_instructions(self) -> HashMap<String, Instruction> {
        let mut hash_map: HashMap<String, Instruction> = HashMap::new();
        for line in self {
            let (id, instruction) = Instruction::from_line(line);
            hash_map.insert(id.to_string(), instruction);
        }
        hash_map
    }
}

fn find_shovel(instructions: &mut HashMap<String, Instruction>) -> Coordinate {
    let instruction_order = instructions.get_instruction_order("SHOVEL".to_string());

    for instruction_id in instruction_order {
        match instructions.get(&instruction_id).expect("instruction not found") {
            Instruction::At(_) => {},
            Instruction::From(coordinate, id) => {
                let other = instructions.get(id).expect("other not found");
                if let Instruction::At(other_coordinate) = other {
                    let coordinate = Coordinate::new(
                        other_coordinate.x + coordinate.x,
                        other_coordinate.y + coordinate.y);
                    instructions.insert(instruction_id, Instruction::At(coordinate));
                } else {
                    panic!("unexpected execution path");
                }
            },
            Instruction::Between(first, second) => {
                let first = instructions.get(first).expect("first not found");
                let second = instructions.get(second).expect("second not found");
                if let Instruction::At(first_coordiante) = first && let Instruction::At(second_coordinate) = second {
                    let coordinate = Coordinate::new(
                        first_coordiante.x + ((second_coordinate.x - first_coordiante.x) / 2),
                        first_coordiante.y + ((second_coordinate.y - first_coordiante.y) / 2),
                    );
                    instructions.insert(instruction_id, Instruction::At(coordinate));
                } else {
                    panic!("unexpected execution path");
                }
            }
        }
    }

    if let Instruction::At(coordinate) = instructions.get("SHOVEL").expect("SHOVEL not found") {
        return coordinate.clone();
    }
    panic!("shovel not found");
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
        let mut instructions = vec!(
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
        let result = find_shovel(&mut instructions);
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
        let result = instructions.get_instruction_order("SHOVEL".to_string());
        assert_eq!(expected, result);
    }
}
