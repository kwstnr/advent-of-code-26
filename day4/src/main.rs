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

