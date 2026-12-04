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

    let amount_of_squares_part_two = forest.get_amount_of_squares_part_two();
    println!("[PART2] amount of squares: {:?}", amount_of_squares_part_two);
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
        let tree_coordinates = self.cells
            .clone()
            .into_iter()
            .enumerate()
            .map(|(row_index, row)| (
                    row_index,
                    row
                        .iter()
                        .enumerate()
                        .filter(|(_column, cell)| **cell == Cell::Tree)
                        .map(|(column, _tree)| column)
                        .collect::<Vec<usize>>()
                ))
            .filter(|(_row_index, row)| !row.is_empty())
            .flat_map(|(row_index, row)| row.into_iter().map(move |column| (row_index, column)))
            .collect::<Vec<(usize, usize)>>();

        Forest::get_amount_of_squares_inner(tree_coordinates)
    }

    fn get_amount_of_squares_inner(tree_coordinates: Vec<(usize, usize)>) -> usize {
        if tree_coordinates.len() <= 1 {
            return 0;
        }
        let coordinates = match tree_coordinates.first() {
            Some(coordinates) => coordinates,
            None => panic!("unexpected empty vector")
        };
        let rest = tree_coordinates[1..].to_vec();
        let horizontal_matches: Vec<(usize, usize)> = rest.clone().into_iter().filter(|(y, _x)| *y == coordinates.0).collect();

        let mut squares = 0;

        for horizontal_match in horizontal_matches {
            let delta_x = horizontal_match.1 - coordinates.1;
            let vertical_contenders = rest.clone().into_iter().filter(|(y, _x)| *y == coordinates.0 + delta_x);
            let actual_edges: Vec<(usize, usize)> = vertical_contenders.into_iter().filter(|(_y, x)| *x == coordinates.1 || *x == horizontal_match.1).collect();
            if actual_edges.len() == 2 {
                squares += 1;
            }
        }

        squares += Forest::get_amount_of_squares_inner(rest);

        squares
    }

    pub fn get_amount_of_squares_part_two(&self) -> usize {
        let mut squares = self.get_amount_of_squares();

        let tree_coordinates = self.cells
            .clone()
            .into_iter()
            .enumerate()
            .map(|(row_index, row)| (
                    row_index,
                    row
                        .iter()
                        .enumerate()
                        .filter(|(_column, cell)| **cell == Cell::Tree)
                        .map(|(column, _tree)| column)
                        .collect::<Vec<usize>>()
                ))
            .filter(|(_row_index, row)| !row.is_empty())
            .flat_map(|(row_index, row)| row.into_iter().map(move |column| (row_index, column)))
            .collect::<Vec<(usize, usize)>>();

        squares += Forest::get_amount_of_squares_part_two_inner(tree_coordinates);
        squares
    }

    fn get_amount_of_squares_part_two_inner(tree_coordinates: Vec<(usize, usize)>) -> usize {
        if tree_coordinates.len() <= 1 {
            return 0;
        }
        let coordinates = match tree_coordinates.first() {
            Some(coordinates) => coordinates,
            None => panic!("unexpected empty vector")
        };
        let rest = tree_coordinates[1..].to_vec();

        let mut squares = 0;

        for other in rest.clone() {
            let delta_x = coordinates.1 as i32 - other.1 as i32;
            let delta_y = coordinates.0 as i32 - other.0 as i32;
            let rest_without_other = rest.clone().into_iter().filter(|(y, x)| other.0 != *y && other.1 != *x).collect();
            if Forest::has_pair_with_delta(rest_without_other, delta_x, delta_y) {
                squares += 1;
            }
        }

        squares += Self::get_amount_of_squares_part_two_inner(rest);

        squares
    }

    fn has_pair_with_delta(tree_coordinates: Vec<(usize, usize)>, delta_x: i32, delta_y: i32) -> bool {
        if tree_coordinates.len() <= 1 {
            return false;
        }
        let coordinates = match tree_coordinates.first() {
            Some(coordinates) => coordinates,
            None => panic!("unexpected empty vector")
        };

        let rest = tree_coordinates[1..].to_vec();

        let has_match = rest.iter().find(|(y, x)| coordinates.0 as i32 + delta_y == *y as i32 && coordinates.1 as i32 + delta_x == *x as i32).is_some();

        if has_match {
            return true;
        }

        Self::has_pair_with_delta(rest, delta_x, delta_y)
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
    
    // get_amount_of_squares_part_two
    #[test]
    fn get_amount_of_squares_part_two_1_1() {
        let forest = vec! {
            "#...#",
            ".....",
            ".....",
            ".....",
            "#...#",
        }.to_forest();
        let expected = 1;
        let result = forest.get_amount_of_squares_part_two();
        assert_eq!(expected, result);
    }

    #[test]
    fn get_amount_of_squares_part_two_1_2() {
        let forest = vec! {
            ".#...",
            "....#",
            ".....",
            "#....",
            "...#.",
        }.to_forest();
        let expected = 1;
        let result = forest.get_amount_of_squares_part_two();
        assert_eq!(expected, result);
    }

    #[test]
    fn get_amount_of_squares_part_two_1_3() {
        let forest = vec! {
            "..#..",
            ".....",
            "#...#",
            ".....",
            "..#..",
        }.to_forest();
        let expected = 1;
        let result = forest.get_amount_of_squares_part_two();
        assert_eq!(expected, result);
    }

    #[test]
    fn get_amount_of_squares_part_two_1_4() {
        let forest = vec! {
            "....#..",
            ".......",
            "#......",
            ".......",
            "......#",
            ".......",
            "..#....",
        }.to_forest();
        let expected = 1;
        let result = forest.get_amount_of_squares_part_two();
        assert_eq!(expected, result);
    }

    #[test]
    fn get_amount_of_squares_part_two_6_1() {
        let forest = vec! {
            "#..#..#",
            ".......",
            ".......",
            "#..#..#",
            ".......",
            ".......",
            "#..#..#",
        }.to_forest();
        let expected = 6;
        let result = forest.get_amount_of_squares_part_two();
        assert_eq!(expected, result);
    }

    #[test]
    fn get_amount_of_squares_part_two_6_2() {
        let forest = vec! {
            "..#....",
            "....#..",
            ".#....#",
            "...#...",
            "#....#.",
            "..#....",
            "....#..",
        }.to_forest();
        let expected = 6;
        let result = forest.get_amount_of_squares_part_two();
        assert_eq!(expected, result);
    }

    #[test]
    fn get_amount_of_squares_part_two_5_1() {
        let forest = vec! {
            "#.###",
            ".##.#",
            "##.##",
            ".#.#.",
            ".##.#",
        }.to_forest();
        let expected = 5;
        let result = forest.get_amount_of_squares_part_two();
        assert_eq!(expected, result);
    }

    #[test]
    fn get_amount_of_squares_part_two_196_1() {
        let forest = vec! {
            "#######",
            "#######",
            "#######",
            "#######",
            "#######",
            "#######",
            "#######",
        }.to_forest();
        let expected = 196;
        let result = forest.get_amount_of_squares_part_two();
        assert_eq!(expected, result);
    }
}
