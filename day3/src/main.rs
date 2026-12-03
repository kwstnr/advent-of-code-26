use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <file_path>", args[0]);
        std::process::exit(1);
    }
    let file_path = &args[1];
    let file_content = std::fs::read_to_string(file_path).expect("Failed to read the file");
    let forest = file_content.trim().lines().collect::<Vec<&str>>().to_forest();
    let amount_of_squares = forest.get_amount_of_squares();
    println!("[PART1] amount of squares: {:?}", amount_of_squares);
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

struct Forest {
    cells: Vec<Vec<Cell>>
}

impl Forest {
    fn from_lines<'a>(lines: impl IntoIterator<Item = &'a str>) -> Self {
        Self {
            cells: lines.into_iter().map(Cell::from_line).collect(),
        }
    }

    pub fn get_amount_of_squares(&self) -> usize {
        0
    }
}

trait ToForest {
    fn to_forest(self) -> Forest;
}

impl ToForest for Vec<&str> {
    fn to_forest(self) -> Forest {
        Forest::from_lines(self)
    }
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

    // get_amount_of_squares
    #[test]
    fn get_amound_of_squares_1_1() {
        let forest = vec! {
            "#...#",
            ".....",
            ".....",
            ".....",
            "#...#"
        }.to_forest();
        let expected = 1;
        let result = forest.get_amount_of_squares();
        assert_eq!(expected, result);
    }

    #[test]
    fn get_amound_of_squares_1_2() {
        let forest = vec! {
            ".#..#",
            ".....",
            ".....",
            ".#..#",
            ".....",
        }.to_forest();
        let expected = 1;
        let result = forest.get_amount_of_squares();
        assert_eq!(expected, result);
    }

    #[test]
    fn get_amound_of_squares_1_3() {
        let forest = vec! {
            ".....",
            ".....",
            ".##..",
            ".##..",
            ".....",
        }.to_forest();
        let expected = 1;
        let result = forest.get_amount_of_squares();
        assert_eq!(expected, result);
    }

    #[test]
    fn get_amound_of_squares_1_4() {
        let forest = vec! {
            "#.###",
            ".##.#",
            "##.##",
            ".#.#.",
            ".##.#",
        }.to_forest();
        let expected = 1;
        let result = forest.get_amount_of_squares();
        assert_eq!(expected, result);
    }

    #[test]
    fn get_amound_of_squares_2_1() {
        let forest = vec! {
            "#..#",
            ".##.",
            ".##.",
            "#..#",
        }.to_forest();
        let expected = 2;
        let result = forest.get_amount_of_squares();
        assert_eq!(expected, result);
    }

    #[test]
    fn get_amound_of_squares_2_2() {
        let forest = vec! {
            "#...#",
            ".....",
            "..#.#",
            ".....",
            "#.#.#",
        }.to_forest();
        let expected = 2;
        let result = forest.get_amount_of_squares();
        assert_eq!(expected, result);
    }

    #[test]
    fn get_amound_of_squares_2_3() {
        let forest = vec! {
            "#...#..",
            ".......",
            "..#...#",
            ".......",
            "#...#..",
            ".......",
            "..#...#",
        }.to_forest();
        let expected = 2;
        let result = forest.get_amount_of_squares();
        assert_eq!(expected, result);
    }

    #[test]
    fn get_amound_of_squares_5_1() {
        let forest = vec! {
            "#.#.#",
            ".....",
            "#.#.#",
            ".....",
            "#.#.#",
        }.to_forest();
        let expected = 5;
        let result = forest.get_amount_of_squares();
        assert_eq!(expected, result);
    }

    #[test]
    fn get_amound_of_squares_30_1() {
        let forest = vec! {
            "#####",
            "#####",
            "#####",
            "#####",
            "#####",
        }.to_forest();
        let expected = 30;
        let result = forest.get_amount_of_squares();
        assert_eq!(expected, result);
    }
}
