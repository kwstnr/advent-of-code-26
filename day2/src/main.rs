fn main() {
    println!("Hello, world!");
}

#[derive(Debug, PartialEq, Eq)]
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
    pos: u8
}

impl Map {
    pub fn init(map: Vec<WAYPOINT>) -> Self {
        Self { map, pos: 0 }
    }

    pub fn get_distance(&mut self, instructions: &[WAYPOINT]) -> u8 {
        0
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
}
