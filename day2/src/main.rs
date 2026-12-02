use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <file_path>", args[0]);
        std::process::exit(1);
    }
    let file_path = &args[1];
    let file_content = std::fs::read_to_string(file_path).expect("Failed to read the file");
    let instructions = WAYPOINT::parse(file_content.trim());
    let mut map = Map::init(WAYPOINT::parse("roygbv"));
    let distance = map.get_distance(&instructions);
    println!("distance {:?}", distance);
}

#[derive(Debug, PartialEq, Eq, Clone)]
enum WAYPOINT {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet
}

impl WAYPOINT {
    pub fn parse(instructions: &str) -> Vec<WAYPOINT> {
        instructions.chars().map(|char| match char {
            'r' => WAYPOINT::Red,
            'o' => WAYPOINT::Orange,
            'y' => WAYPOINT::Yellow,
            'g' => WAYPOINT::Green,
            'b' => WAYPOINT::Blue,
            'v' => WAYPOINT::Violet,
            _ => panic!("no valid instruction")
        }).collect()
    }
}

struct Map {
    map: Vec<WAYPOINT>,
    pos: usize
}

impl Map {
    pub fn init(map: Vec<WAYPOINT>) -> Self {
        Self { map, pos: 0 }
    }

    pub fn get_distance(&mut self, instructions: &[WAYPOINT]) -> usize {
        let mut distance: usize = 0;
        for instruction in instructions {
            let waypoints_right_of_current_pos = &self.map.clone()[self.pos..];
            if let Some(position) = waypoints_right_of_current_pos.iter().position(|waypoint| waypoint == instruction) {
                if position == 0 {
                    distance += self.map.len();
                } else {
                    distance += position;
                    self.pos += position;
                    self.pos %= self.map.len();
                }
            } else {
                let waypoints_left_of_current_pos = &self.map.clone()[..self.pos];
                if let Some(position) = waypoints_left_of_current_pos.iter().position(|waypoint| waypoint == instruction) {
                    distance += position + (self.map.len() - self.pos);
                    self.pos = position;
                } else {
                    panic!("No waypoint found");
                }
            }
        }
        distance
    }

    pub fn rearrange_instructions(&self, instructions: &[WAYPOINT]) -> Vec<WAYPOINT> {
        vec!()
    }
}

#[cfg(test)]
mod test {
    use super::*;
    
    // parse
    #[test]
    fn parse_roygbv() {
        let input = "roygbv";
        let expected = vec!(WAYPOINT::Red, WAYPOINT::Orange, WAYPOINT::Yellow, WAYPOINT::Green, WAYPOINT::Blue, WAYPOINT::Violet);
        let result = WAYPOINT::parse(input);
        assert_eq!(expected, result);
    }

    #[test]
    fn parse_obbv() {
        let input = "obbv";
        let expected = vec!(WAYPOINT::Orange, WAYPOINT::Blue, WAYPOINT::Blue, WAYPOINT::Violet);
        let result = WAYPOINT::parse(input);
        assert_eq!(expected, result);
    }

    // get_distance
    #[test]
    fn get_distance_1() {
        let mut map = Map::init(WAYPOINT::parse("roygbv"));
        let instructions = WAYPOINT::parse("obbvb");
        let expected_distance = 16;
        let distance = map.get_distance(&instructions);
        assert_eq!(expected_distance, distance);
    }

    #[test]
    fn get_distance_2() {
        let mut map = Map::init(WAYPOINT::parse("roygbv"));
        let instructions = WAYPOINT::parse("roygbv");
        let expected_distance = 11;
        let distance = map.get_distance(&instructions);
        assert_eq!(expected_distance, distance);
    }

    #[test]
    fn get_distance_3() {
        let mut map = Map::init(WAYPOINT::parse("roygbv"));
        let instructions = WAYPOINT::parse("vbgyor");
        let expected_distance = 30;
        let distance = map.get_distance(&instructions);
        assert_eq!(expected_distance, distance);
    }

    #[test]
    fn get_distance_4() {
        let mut map = Map::init(WAYPOINT::parse("roygbv"));
        let instructions = WAYPOINT::parse("vvvvvv");
        let expected_distance = 35;
        let distance = map.get_distance(&instructions);
        assert_eq!(expected_distance, distance);
    }

    // rearrange_instructions
    #[test]
    fn rearrange_instructions_1() {
        let map = Map::init(WAYPOINT::parse("roygbv"));
        let instructions = WAYPOINT::parse("rybryb");
        let expected = WAYPOINT::parse("rrbbyy");
        let result = map.rearrange_instructions(&instructions);
        assert_eq!(expected, result);
    }

    #[test]
    fn rearrange_instructions_2() {
        let map = Map::init(WAYPOINT::parse("roygbv"));
        let instructions = WAYPOINT::parse("vrvbvg");
        let expected = WAYPOINT::parse("rvvvbg");
        let result = map.rearrange_instructions(&instructions);
        assert_eq!(expected, result);
    }

    // part two
    #[test]
    fn get_distance_part_two_1() {
        let mut map = Map::init(WAYPOINT::parse("roygbv"));
        let instructions = WAYPOINT::parse("groovyyoyo");
        let instructions = map.rearrange_instructions(&instructions);
        let expected_distance = 55;
        let distance = map.get_distance(&instructions);
        assert_eq!(expected_distance, distance);
    }

    #[test]
    fn get_distance_part_two_2() {
        let mut map = Map::init(WAYPOINT::parse("roygbv"));
        let instructions = WAYPOINT::parse("roygbvroygbvroygbv");
        let instructions = map.rearrange_instructions(&instructions);
        let expected_distance = 103;
        let distance = map.get_distance(&instructions);
        assert_eq!(expected_distance, distance);
    }
}
