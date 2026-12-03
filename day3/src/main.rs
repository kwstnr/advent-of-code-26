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

#[derive(Debug, PartialEq, Eq, Clone)]
enum Cell {
    Tree,
    Ground
}

impl Cell {
    pub fn from_char(char: char) -> Self {
        match char {
            '#' => Self::Tree,
            '.' => Self::Ground,
            _ => panic!("unexpected char")
        }
    }

    pub fn from_line(line: &str) -> Vec<Self> {
        line.chars().map(Self::from_char).collect()
    }
}

fn get_amount_of_squares(forest: Vec<Vec<Cell>>) -> usize {
    0
}

#[cfg(test)]
mod test {
    use super::*;

    // from_char
    #[test]
    fn from_char_tree() {
        let char = '#';
        let expected = Cell::Tree;
        let result = Cell::from_char(char);
        assert_eq!(expected, result);
    }
    
    #[test]
    fn from_char_ground() {
        let char = '.';
        let expected = Cell::Ground;
        let result = Cell::from_char(char);
        assert_eq!(expected, result);
    }

    // from_line
    #[test]
    fn from_line_1() {
        let line = "#...#";
        let expected = vec!(Cell::Tree, Cell::Ground, Cell::Ground, Cell::Ground, Cell::Tree);
        let result = Cell::from_line(line);
        assert_eq!(expected, result);
    }

    #[test]
    fn from_line_2() {
        let line = ".##.";
        let expected = vec!(Cell::Ground, Cell::Tree, Cell::Tree, Cell::Ground);
        let result = Cell::from_line(line);
        assert_eq!(expected, result);
    }
}
