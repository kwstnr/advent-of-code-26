// TODO: refactor coordinate to only contain x and y and coordinates vector to be a tuple of usize
// and coordinate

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
    let grid = file_content.trim().lines().collect::<Vec<&str>>().to_grid();

    let center = grid.find_center();
    println!("[PART 1] {:?}", center);

    // part 2
    let coordinates = vec!(
        Coordinate { number: 1, x: 47, y: 30 },
        Coordinate { number: 2, x: 29, y: 59 },
        Coordinate { number: 3, x: 56, y: 35 },
    );
    let mut structured_grid = grid.to_structured_grid();
    structured_grid.rotate(coordinates);
    let result = structured_grid.find_coordinate(2026);
    println!("[PART 2] {:?}", (result.x, result.y));
}

#[derive(Debug, PartialEq, Eq, Clone)]
struct Light {
    number: usize,
    neighbours: Vec<usize>
}

struct Grid {
    lights: Vec<Light>
}

struct StructuredGrid {
    lights: Vec<Vec<usize>>
}

#[derive(Debug, PartialEq, Eq)]
struct Coordinate {
    number: usize,
    x: usize,
    y: usize,
}

trait ToLight {
    fn to_light(self) -> Vec<Light>;
}

trait ToGrid {
    fn to_grid(self) -> Grid;
}

impl Light {
    pub fn combine(lights: Vec<Light>) -> Vec<Light> {
        let mut by_number: HashMap<usize, Vec<usize>> = HashMap::new();

        for light in lights {
            by_number.entry(light.number).or_insert(vec!()).extend(light.neighbours);
        }

        by_number
            .into_iter()
            .map(|(number, neighbours)| Light { number, neighbours })
            .collect()
    }
}

impl Grid {
    pub fn find_center(&self) -> usize {
        if self.lights.len() == 1 {
            return self.lights[0].number;
        }
        let border_numbers: HashSet<usize> = self.lights
            .iter()
            .filter(|light| light.neighbours.len() < 4)
            .map(|light| light.number)
            .collect();
        let inner_grid = Self {
            lights: self.lights
                .clone()
                .into_iter()
                .filter(|light| !border_numbers.contains(&light.number))
                .map(|light| Light {
                    number: light.number,
                    neighbours: light.neighbours.into_iter().filter(|neighbour| !border_numbers.contains(neighbour)).collect()
                })
            .collect()
        };

        inner_grid.find_center()
    }

    pub fn to_structured_grid(&self) -> StructuredGrid {
        let width = self.lights.len();
        let center = width - (width / 2);

        panic!("not_implemented");
    }
}

impl StructuredGrid {
    pub fn rotate(&mut self, coordinates: Vec<Coordinate>) {
        panic!("not implemented")
    }

    pub fn find_coordinate(&self, number: usize) -> Coordinate {
        panic!("not implemented");
    }
}

impl ToLight for &str {
    fn to_light(self) -> Vec<Light> {
        let split: Vec<&str> = self.split('-').collect();        
        let num: usize = split.first().expect("light num not found").parse().expect("light num could not be parsed");
        let others: Vec<usize> = split[1..]
            .iter()
            .flat_map(|group| group.split(','))
            .map(|other| other.parse().expect("other could not be parsed"))
            .collect();

        let mut lights: Vec<Light> = others
            .iter()
            .map(|other| Light {
                number: *other,
                neighbours: vec!(num)
            })
            .collect();
        lights.push(Light {
            number: num,
            neighbours: others.clone()
        });

        lights
    }
}

impl ToGrid for Vec<&str> {
    fn to_grid(self) -> Grid {
        Grid {
            lights: Light::combine(self
                .into_iter()
                .flat_map(ToLight::to_light)
                .collect())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_same_lights(mut expected: Vec<Light>, mut result: Vec<Light>) {
        for lights in [&mut expected, &mut result] {
            for light in lights.iter_mut() {
                light.neighbours.sort_unstable();
            }
            lights.sort_unstable_by(|a, b| {
                (a.number, &a.neighbours).cmp(&(b.number, &b.neighbours))
            });
        }
        assert_eq!(expected, result);
    }

    // ToLight
    #[test]
    fn to_light_1() {
        let str = "7-8";
        let expected = vec!(
            Light {
                number: 7,
                neighbours: vec!(8)
            },
            Light {
                number: 8,
                neighbours: vec!(7)
            },
        );
        let result = str.to_light();
        assert_same_lights(expected, result);
    }

    #[test]
    fn to_light_2() {
        let str = "5-7,6,2";
        let expected = vec!(
            Light {
                number: 5,
                neighbours: vec!(7, 6, 2)
            },
            Light {
                number: 7,
                neighbours: vec!(5)
            },
            Light {
                number: 6,
                neighbours: vec!(5)
            },
            Light {
                number: 2,
                neighbours: vec!(5)
            },
        );
        let result = str.to_light();
        assert_same_lights(expected, result);
    }

    // ToGrid
    #[test]
    fn to_grid() {
        let lines = vec!(
            "7-8",
            "6-9,8",
            "1-4,6",
            "5-7,6,2",
            "9-2,4",
            "3-1",
            "8-3",
        );
        let expected = Grid {
            lights: vec!(
                Light {
                    number: 4,
                    neighbours: vec!(9,1),
                },
                Light {
                    number: 9,
                    neighbours: vec!(4,6,2)
                },
                Light {
                    number: 2,
                    neighbours: vec!(9, 5)
                },
                Light {
                    number: 1,
                    neighbours: vec!(4,6,3),
                },
                Light {
                    number: 6,
                    neighbours: vec!(1,9,5,8),
                },
                Light {
                    number: 5,
                    neighbours: vec!(6,2,7),
                },
                Light {
                    number: 3,
                    neighbours: vec!(1,8),
                },
                Light {
                    number: 8,
                    neighbours: vec!(3,6,7),
                },
                Light {
                    number: 7,
                    neighbours: vec!(8,5),
                },
            )
        };
        let result = lines.to_grid();
        assert_same_lights(expected.lights, result.lights);
    }

    // Light::combine
    #[test]
    fn combine_1() {
        let input = vec!(
            Light {
                number: 5,
                neighbours: vec!(2)
            },
            Light {
                number: 2,
                neighbours: vec!(5)
            },
            Light {
                number: 2,
                neighbours: vec!(9)
            },
            Light {
                number: 9,
                neighbours: vec!(2)
            },
        );
        let expected = vec!(
            Light {
                number: 2,
                neighbours: vec!(5, 9)
            },
            Light {
                number: 5,
                neighbours: vec!(2)
            },
            Light {
                number: 9,
                neighbours: vec!(2)
            },
        );
        let result = Light::combine(input);
        assert_same_lights(expected, result);
    }

    // Grid::find_center
    #[test]
    fn find_center() {
        let lines = vec!(
            "7-8",
            "6-9,8",
            "1-4,6",
            "5-7,6,2",
            "9-2,4",
            "3-1",
            "8-3",
        );
        let grid = lines.to_grid();
        let expected = 6;
        let result = grid.find_center();
        assert_eq!(expected, result);
    }

    // Grid::to_structured_grid
    #[test]
    fn to_structured_grid() {
        let lines = vec!(
            "7-8",
            "6-9,8",
            "1-4,6",
            "5-7,6,2",
            "9-2,4",
            "3-1",
            "8-3",
        );
        let grid = lines.to_grid();
        let expected = vec!(
            vec!(4,9,2),
            vec!(1,6,5),
            vec!(3,8,7),
        );
        let result = grid.to_structured_grid().lights;
        assert_eq!(expected, result);
    }

    // StructuredGrid::rotate
    #[test]
    fn rotate() {
        let lines = vec!(
            "7-8",
            "6-9,8",
            "1-4,6",
            "5-7,6,2",
            "9-2,4",
            "3-1",
            "8-3",
        );
        let coordinates = vec!(
            Coordinate { number: 1, x: 11, y: 20 },
            Coordinate { number: 2, x: 10, y: 22 },
            Coordinate { number: 3, x: 12, y: 20 },
        );
        let grid = lines.to_grid();
        let expected = vec!(
            vec!(4,9,2),
            vec!(1,6,5),
            vec!(3,8,7),
        );
        let mut structured_grid = grid.to_structured_grid();
        structured_grid.rotate(coordinates);
        let result = structured_grid.lights;
        assert_eq!(expected, result);
    }

    // StructuredGrid::find_coordinate
    #[test]
    fn find_coordinate() {
        let lines = vec!(
            "7-8",
            "6-9,8",
            "1-4,6",
            "5-7,6,2",
            "9-2,4",
            "3-1",
            "8-3",
        );
        let coordinates = vec!(
            Coordinate { number: 1, x: 11, y: 20 },
            Coordinate { number: 2, x: 10, y: 22 },
            Coordinate { number: 3, x: 12, y: 20 },
        );
        let grid = lines.to_grid();
        let expected = Coordinate {
            number: 7,
            x: 12,
            y: 22
        };
        let mut structured_grid = grid.to_structured_grid();
        structured_grid.rotate(coordinates);
        let result = structured_grid.find_coordinate(7);
        assert_eq!(expected, result);
    }
}
