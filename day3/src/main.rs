use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <file_path>", args[0]);
        std::process::exit(1);
    }
    let file_path = &args[1];
    let file_content = std::fs::read_to_string(file_path).expect("Failed to read the file");
    let forest: Vec<Vec<Cell>> = file_content
        .trim()
        .lines()
        .map(Cell::from_line)
        .collect();
    let amount_of_squares = get_amount_of_squares(forest);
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

    // get_amount_of_squares
    #[test]
    fn get_amound_of_squares_1_1() {
        let forest: Vec<Vec<Cell>> = vec! {
            "#...#",
            ".....",
            ".....",
            ".....",
            "#...#"
        }.into_iter().map(Cell::from_line).collect();
        let expected = 1;
        let result = get_amount_of_squares(forest);
        assert_eq!(expected, result);
    }

    #[test]
    fn get_amound_of_squares_1_2() {
        let forest: Vec<Vec<Cell>> = vec! {
            ".#..#",
            ".....",
            ".....",
            ".#..#",
            ".....",
        }.into_iter().map(Cell::from_line).collect();
        let expected = 1;
        let result = get_amount_of_squares(forest);
        assert_eq!(expected, result);
    }

    #[test]
    fn get_amound_of_squares_1_3() {
        let forest: Vec<Vec<Cell>> = vec! {
            ".....",
            ".....",
            ".##..",
            ".##..",
            ".....",
        }.into_iter().map(Cell::from_line).collect();
        let expected = 1;
        let result = get_amount_of_squares(forest);
        assert_eq!(expected, result);
    }

    #[test]
    fn get_amound_of_squares_1_4() {
        let forest: Vec<Vec<Cell>> = vec! {
            "#.###",
            ".##.#",
            "##.##",
            ".#.#.",
            ".##.#",
        }.into_iter().map(Cell::from_line).collect();
        let expected = 1;
        let result = get_amount_of_squares(forest);
        assert_eq!(expected, result);
    }

    #[test]
    fn get_amound_of_squares_2_1() {
        let forest: Vec<Vec<Cell>> = vec! {
            "#..#",
            ".##.",
            ".##.",
            "#..#",
        }.into_iter().map(Cell::from_line).collect();
        let expected = 2;
        let result = get_amount_of_squares(forest);
        assert_eq!(expected, result);
    }

    #[test]
    fn get_amound_of_squares_2_2() {
        let forest: Vec<Vec<Cell>> = vec! {
            "#...#",
            ".....",
            "..#.#",
            ".....",
            "#.#.#",
        }.into_iter().map(Cell::from_line).collect();
        let expected = 2;
        let result = get_amount_of_squares(forest);
        assert_eq!(expected, result);
    }

    #[test]
    fn get_amound_of_squares_2_3() {
        let forest: Vec<Vec<Cell>> = vec! {
            "#...#..",
            ".......",
            "..#...#",
            ".......",
            "#...#..",
            ".......",
            "..#...#",
        }.into_iter().map(Cell::from_line).collect();
        let expected = 2;
        let result = get_amount_of_squares(forest);
        assert_eq!(expected, result);
    }

    #[test]
    fn get_amound_of_squares_5_1() {
        let forest: Vec<Vec<Cell>> = vec! {
            "#.#.#",
            ".....",
            "#.#.#",
            ".....",
            "#.#.#",
        }.into_iter().map(Cell::from_line).collect();
        let expected = 5;
        let result = get_amount_of_squares(forest);
        assert_eq!(expected, result);
    }

    #[test]
    fn get_amound_of_squares_30_1() {
        let forest: Vec<Vec<Cell>> = vec! {
            "#####",
            "#####",
            "#####",
            "#####",
            "#####",
        }.into_iter().map(Cell::from_line).collect();
        let expected = 30;
        let result = get_amount_of_squares(forest);
        assert_eq!(expected, result);
    }
}
