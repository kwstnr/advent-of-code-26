mod part_two;

use std::env;
use std::collections::{HashMap, HashSet};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <file_path>", args[0]);
        std::process::exit(1);
    }
    let file_path = &args[1];
    let file_content = std::fs::read_to_string(file_path).expect("Failed to read the file");
    let instructions = file_content.lines().collect::<Vec<&str>>().to_instructions();

    let shovel_location = find("SHOVEL".to_string(), &instructions);
    println!("[PART 1] SHOVEL at {:?}", shovel_location);

    let x_location = part_two::find("X", &instructions);
    println!("[PART 2] X at {:?}", x_location);
}

#[derive(Debug, PartialEq, Eq, Clone)]
struct Coordinate {
    x: isize,
    y: isize,
}

#[derive(Debug, PartialEq, Eq, Clone)]
enum Instruction {
    At(Coordinate),
    From(Coordinate, String),
    Between(String, String),
    Reflect { midpoint: String, endpoint: String },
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

    pub fn contains_id(&self, id: &str) -> bool {
        match self {
            Instruction::At(_) => false,
            Instruction::Reflect { midpoint, endpoint } => midpoint == id || endpoint == id,
            Instruction::Between(a, b) => a == id || b == id,
            Instruction::From(_, a) => a == id
        }
    }
}

trait ToInstructions {
    fn to_instructions(self) -> HashMap<String, Vec<Instruction>>;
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
    fn to_instructions(self) -> HashMap<String, Vec<Instruction>> {
        let mut hash_map: HashMap<String, Vec<Instruction>> = HashMap::new();
        for line in self {
            let (id, instruction) = Instruction::from_line(line);
            //hash_map.insert(id.to_string(), vec!(instruction));
            hash_map
                .entry(id.to_string())
                .and_modify(|instrs| {
                    let new = instrs;
                    new.push(instruction.clone());
                })
                .or_insert(vec!(instruction));
        }
        hash_map
    }
}

fn solve_for(id: &str, instructions: &HashMap<String, Vec<Instruction>>) -> Vec<Instruction> {
    let mut choices = Vec::new();
    for instruction in instructions.get(id).into_iter().flatten() {
        let Instruction::From(offset, base) = instruction else { continue };
        for (other, candidates) in instructions {
            if other == id {
                continue;
            }
            for candidate in candidates {
                if let Instruction::From(other_offset, other_base) = candidate
                    && other_base == base
                {
                    choices.push(Instruction::From(
                        Coordinate::new(offset.x - other_offset.x, offset.y - other_offset.y),
                        other.clone(),
                    ));
                }
            }
        }
    }

    for (owner, instr_set) in instructions {
        for instruction in instr_set.iter().filter(|instruction| instruction.contains_id(id)) {
            match instruction {
                Instruction::Between(a, b) => {
                    let shared = if a == id { b } else { a };
                    for candidate in instr_set {
                        let other_endpoint = match candidate {
                            Instruction::Between(left, right) if left == shared && right != id => right,
                            Instruction::Between(left, right) if right == shared && left != id => left,
                            _ => continue,
                        };
                        choices.push(Instruction::From(Coordinate::new(0, 0), other_endpoint.clone()));
                    }
                }
                Instruction::From(offset, _) => {
                    choices.push(Instruction::From(
                        Coordinate::new(-offset.x, -offset.y),
                        owner.clone(),
                    ));
                }
                Instruction::At(_) | Instruction::Reflect { .. } => {}
            }
        }
    }
    for (owner, instr_set) in instructions {
        for instruction in instr_set {
            if let Instruction::Between(a, b) = instruction
                && (a == id || b == id)
            {
                let shared = if a == id { b } else { a };
                choices.push(Instruction::Reflect {
                    midpoint: owner.clone(),
                    endpoint: shared.clone(),
                });
            }
        }
    }
    choices
}

fn midpoint_offsets(instructions: &HashMap<String, Vec<Instruction>>) -> HashMap<String, Vec<Instruction>> {
    fn endpoint_options<'a>(
        id: &'a str,
        instructions: &'a HashMap<String, Vec<Instruction>>,
    ) -> Vec<(&'a str, Coordinate)> {
        let mut options = vec![(id, Coordinate::new(0, 0))];
        for instruction in instructions.get(id).into_iter().flatten() {
            if let Instruction::From(offset, base) = instruction {
                options.push((base, offset.clone()));
            }
        }
        options
    }

    let mut groups = HashMap::<(&str, &str), Vec<(&str, Coordinate)>>::new();
    for (owner, choices) in instructions {
        for instruction in choices {
            let Instruction::Between(first, second) = instruction else { continue };
            let right_options = endpoint_options(second, instructions);
            for (left, left_offset) in endpoint_options(first, instructions) {
                for (right, right_offset) in &right_options {
                    let pair = if left <= *right { (left, *right) } else { (*right, left) };
                    let sum = Coordinate::new(
                        left_offset.x + right_offset.x,
                        left_offset.y + right_offset.y,
                    );
                    groups.entry(pair).or_default().push((owner, sum));
                }
            }
        }
    }

    let mut derived = HashMap::<String, Vec<Instruction>>::new();
    for entries in groups.values() {
        for (index, (owner, sum)) in entries.iter().enumerate() {
            for (other, other_sum) in &entries[index + 1..] {
                let dx = sum.x - other_sum.x;
                let dy = sum.y - other_sum.y;
                if owner == other || dx % 2 != 0 || dy % 2 != 0 {
                    continue;
                }
                derived.entry(owner.to_string()).or_default().push(
                    Instruction::From(Coordinate::new(dx / 2, dy / 2), other.to_string()),
                );
                derived.entry(other.to_string()).or_default().push(
                    Instruction::From(Coordinate::new(-dx / 2, -dy / 2), owner.to_string()),
                );
            }
        }
    }
    derived
}

fn prepare_instruction_order(
    id: &str,
    instructions: &HashMap<String, Vec<Instruction>>,
    midpoint_choices: &HashMap<String, Vec<Instruction>>,
    visiting: &mut HashSet<String>,
    order: &mut Vec<(String, Instruction)>,
) -> Result<(), String> {
    if !visiting.insert(id.to_string()) {
        return Err(format!("circular dependency at {id}"));
    }

    let stored = instructions.get(id).into_iter().flatten().cloned();
    let derived = std::iter::once_with(|| solve_for(id, instructions)).flatten();
    let mut failure = format!("no instruction could be derived for {id}");

    let midpoint = midpoint_choices.get(id).into_iter().flatten().cloned();
    for instruction in stored.chain(midpoint).chain(derived) {
        let checkpoint = order.len();
        let result = match &instruction {
            Instruction::At(_) => Ok(()),
            Instruction::From(_, reference) => {
                prepare_instruction_order(reference, instructions, midpoint_choices, visiting, order)
            }
            Instruction::Between(first, second)
            | Instruction::Reflect { midpoint: first, endpoint: second } => {
                prepare_instruction_order(second, instructions, midpoint_choices, visiting, order)
                    .and_then(|()| prepare_instruction_order(first, instructions, midpoint_choices, visiting, order))
            }
        };

        match result {
            Ok(()) => {
                order.push((id.to_string(), instruction));
                visiting.remove(id);
                return Ok(());
            }
            Err(error) => {
                order.truncate(checkpoint);
                failure = error;
            }
        }
    }

    visiting.remove(id);
    Err(failure)
}

fn find(id: String, instructions: &HashMap<String, Vec<Instruction>>) -> Coordinate {
    let mut instruction_order = Vec::new();
    prepare_instruction_order(&id, instructions, &midpoint_offsets(instructions), &mut HashSet::new(), &mut instruction_order)
        .unwrap_or_else(|error| panic!("cannot find {id}: {error}"));

    let mut coordinates = HashMap::<String, Coordinate>::new();
    for (instruction_id, instruction) in instruction_order {
        let coordinate = match instruction {
            Instruction::At(coordinate) => coordinate,
            Instruction::From(offset, reference) => {
                let base = &coordinates[&reference];
                Coordinate::new(base.x + offset.x, base.y + offset.y)
            }
            Instruction::Reflect { midpoint, endpoint } => {
                let midpoint = &coordinates[&midpoint];
                let endpoint = &coordinates[&endpoint];
                Coordinate::new(2 * midpoint.x - endpoint.x, 2 * midpoint.y - endpoint.y)
            }
            Instruction::Between(first, second) => {
                let first = &coordinates[&first];
                let second = &coordinates[&second];
                Coordinate::new(
                    first.x + (second.x - first.x) / 2,
                    first.y + (second.y - first.y) / 2,
                )
            }
        };
        coordinates.insert(instruction_id, coordinate);
    }

    coordinates.remove(&id).expect("target coordinate not found")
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
        expected.insert("A".to_string(), vec!(Instruction::At(Coordinate::new(10606,13707))));
        expected.insert("B".to_string(), vec!(Instruction::From(Coordinate::new(17,-161), "A".to_string())));
        expected.insert("C".to_string(), vec!(Instruction::From(Coordinate::new(-91,60), "D".to_string())));
        expected.insert("E".to_string(), vec!(Instruction::At(Coordinate::new(10379,13888))));
        expected.insert("G".to_string(), vec!(Instruction::From(Coordinate::new(0,0), "H".to_string())));
        expected.insert("SHOVEL".to_string(), vec!(Instruction::Between("F".to_string(), "C".to_string())));
        expected.insert("F".to_string(), vec!(Instruction::At(Coordinate::new(9960,13817))));
        expected.insert("D".to_string(), vec!(Instruction::Between("E".to_string(), "B".to_string())));

        let result = lines.to_instructions();
        assert_eq!(expected, result);
    }

    #[test]
    fn to_instructions_2() {
        let lines = vec!(
            "HVQP is between GHRCRD and JVC",
            "HVQP is between JVC and X",
        );
        let mut expected = HashMap::new();
        expected.insert("HVQP".to_string(), vec!(Instruction::Between("GHRCRD".to_string(), "JVC".to_string()),
                 Instruction::Between("JVC".to_string(), "X".to_string())));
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
        let result = find("SHOVEL".to_string(), &instructions);
        assert_eq!(expected, result);
    }

    #[test]
    fn find_tries_another_instruction_after_a_cycle() {
        let instructions = vec![
            "X is +1,+1 from A",
            "A is +0,+0 from X",
            "A is at 5,6",
        ]
        .to_instructions();

        assert_eq!(find("X".to_string(), &instructions), Coordinate::new(6, 7));
    }

    #[test]
    fn find_derives_an_alternative_after_stored_instructions_fail() {
        let instructions = vec![
            "X is +1,+1 from A",
            "A is +0,+0 from X",
            "M is between A and B",
            "M is between C and B",
            "C is at 5,6",
        ]
        .to_instructions();

        assert_eq!(find("X".to_string(), &instructions), Coordinate::new(6, 7));
    }

    #[test]
    fn find_compares_midpoints_after_substituting_offsets() {
        let instructions = vec![
            "R is between NG and BMGDBD",
            "WJP is between PC and PQNF",
            "BMGDBD is +99,+151 from PQNF",
            "PC is -99,-151 from NG",
            "WJP is at 10,20",
        ]
        .to_instructions();

        assert_eq!(find("R".to_string(), &instructions), Coordinate::new(109, 171));
    }

    #[test]
    fn find_solves_a_midpoint_backward() {
        let instructions = vec![
            "M is between X and A",
            "M is at 10,20",
            "A is at 7,15",
        ]
        .to_instructions();

        assert_eq!(find("X".to_string(), &instructions), Coordinate::new(13, 25));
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
        let mut order = Vec::new();
        prepare_instruction_order("SHOVEL", &instructions, &midpoint_offsets(&instructions), &mut HashSet::new(), &mut order)
            .unwrap();
        let result: Vec<_> = order.into_iter().map(|(id, _)| id).collect();
        assert_eq!(expected, result);
    }

    #[test]
    fn instruction_contains_id_1() {
        let id = "b".to_string();
        let instruction = Instruction::At(Coordinate::new(1,1));
        let expected = false;
        let result = instruction.contains_id(&id);
        assert_eq!(expected, result);
    }

    #[test]
    fn instruction_contains_id_2() {
        let id = "b".to_string();
        let instruction = Instruction::From(Coordinate::new(1,1), "a".to_string());
        let expected = false;
        let result = instruction.contains_id(&id);
        assert_eq!(expected, result);
    }

    #[test]
    fn instruction_contains_id_3() {
        let id = "b".to_string();
        let instruction = Instruction::From(Coordinate::new(1,1), "b".to_string());
        let expected = true;
        let result = instruction.contains_id(&id);
        assert_eq!(expected, result);
    }

    #[test]
    fn instruction_contains_id_4() {
        let id = "b".to_string();
        let instruction = Instruction::Between("a".to_string(), "c".to_string());
        let expected = false;
        let result = instruction.contains_id(&id);
        assert_eq!(expected, result);
    }

    #[test]
    fn instruction_contains_id_5() {
        let id = "b".to_string();
        let instruction = Instruction::Between("b".to_string(), "c".to_string());
        let expected = true;
        let result = instruction.contains_id(&id);
        assert_eq!(expected, result);
    }

    #[test]
    fn instruction_contains_id_6() {
        let id = "b".to_string();
        let instruction = Instruction::Between("a".to_string(), "b".to_string());
        let expected = true;
        let result = instruction.contains_id(&id);
        assert_eq!(expected, result);
    }
}
