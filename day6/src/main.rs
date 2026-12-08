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
        (1, Coordinate { x: 47, y: 30 }),
        (2, Coordinate { x: 29, y: 59 }),
        (3, Coordinate { x: 56, y: 35 }),
    );
    let mut structured_grid = grid.to_structured_grid();
    structured_grid.orientate(coordinates);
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
    origin: Coordinate,
    lights: Vec<Vec<usize>>
}

#[derive(Debug, PartialEq, Eq, Clone)]
struct Coordinate {
    x: usize,
    y: usize,
}

#[derive(Debug, PartialEq, Eq)]
struct Vector {
    origin: usize,
    dest: usize,
    x: isize,
    y: isize
}

trait ToLight {
    fn to_light(self) -> Vec<Light>;
}

trait ToGrid {
    fn to_grid(self) -> Grid;
}

trait ToVectors {
    fn to_vectors(&self) -> Vec<Vector>;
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
        if self.lights.len() == 1 {
            return StructuredGrid {
                origin: Coordinate { x: 0, y: 0 },
                lights: vec!(vec!(self.lights[0].number))
            }
        }

        let border_numbers: HashMap<usize, Vec<usize>> = self.lights
            .iter()
            .filter(|light| light.neighbours.len() < 4)
            .map(|light| (light.number, light.neighbours.clone()))
            .collect();
        let inner_grid = Self {
            lights: self.lights
                .clone()
                .into_iter()
                .filter(|light| !border_numbers.contains_key(&light.number))
                .map(|light| Light {
                    number: light.number,
                    neighbours: light.neighbours.into_iter().filter(|neighbour| !border_numbers.contains_key(neighbour)).collect()
                })
            .collect(),
        };

        let inner_structured_grid = inner_grid.to_structured_grid();
        let mut structured_grid: Vec<Vec<usize>> = vec!(vec!(); inner_structured_grid.lights.len() + 2);

        if inner_structured_grid.lights.len() == 1 {
            // inner grid is 1x1
            // TODO: have to find all items
            let corners: Vec<(usize, &Vec<usize>)> = border_numbers
                .iter()
                .filter(|(_, neighbours)| neighbours.len() == 2)
                .map(|(num, neighbours)| (*num, neighbours))
                .collect();

            let mut hashset: HashSet<usize> = HashSet::new();
            structured_grid[0].push(corners[0].0);
            hashset.insert(corners[0].0);
            structured_grid[0].push(corners[0].1[0]);
            hashset.insert(corners[0].1[0]);
            structured_grid[1].push(corners[0].1[1]);
            hashset.insert(corners[0].1[1]);


            let second_corner = corners
                .iter()
                .find(|(num, neighbours)| neighbours.iter().find(|neighbour| **neighbour == corners[0].1[0]).is_some() && !hashset.contains(num))
                .expect("second_corner not found");

            structured_grid[0].push(second_corner.0);
            hashset.insert(second_corner.0);
            structured_grid[1].push(inner_structured_grid.lights[0][0]);
            hashset.insert(inner_structured_grid.lights[0][0]);

            let right_side = second_corner.1.iter().find(|neighbour| !hashset.contains(neighbour)).expect("sybau idk");
            structured_grid[1].push(*right_side);
            hashset.insert(*right_side);

            let bottom_left = border_numbers
                .iter()
                .filter(|(num, _)| !hashset.contains(num))
                .filter(|(_, neighbours)| neighbours.len() == 2)
                .find(|(_, neighbours)| neighbours.iter().find(|neighbour| **neighbour == structured_grid[1][0]).is_some())
                .expect("sybau 2");
            structured_grid[2].push(*bottom_left.0);
            hashset.insert(*bottom_left.0);

            let bottom_center = *bottom_left.1.iter().find(|neighbour| !hashset.contains(*neighbour)).expect("sybau 3");
            structured_grid[2].push(bottom_center);
            hashset.insert(bottom_center);
            let rest = border_numbers
                .iter()
                .find(|(num, _)| !hashset.contains(num))
                .expect("sybau 4");
            structured_grid[2].push(*rest.0);
            hashset.insert(*rest.0);
        } else {
            // only if inner structured_grid is > 1x1
            for (y, row) in inner_structured_grid.lights.iter().enumerate() {
                let last_y = inner_structured_grid.lights.len();
                let y = y+1;

                let mut leftover_numbers: Vec<usize> = vec!();
                let mut leftover_neighbours: Vec<(usize, &Vec<usize>)> = vec!();

                for (x, item) in row.iter().enumerate() {
                    let neighbouring_items: Vec<(usize, &Vec<usize>)> = border_numbers
                        .iter()
                        .filter(|(_num, neighbours)| neighbours.contains(item))
                        .map(|(num, neighbours)| (*num, neighbours))
                        .collect();

                    let last_x = row.len() - 1;
                    match x {
                        0 if y == 1 => {
                            // has to insert in front of element and in row above
                            if neighbouring_items.len() != 2 {
                                panic!("something unexpected happened");
                            }

                            leftover_numbers.push(*item);
                            leftover_neighbours.extend(neighbouring_items)
                        }
                        0 if y == last_y => {
                            // has to insert in front of element and in row below
                            if neighbouring_items.len() != 2 {
                                panic!("something unexpected happened");
                            }

                            // find top_left
                            let top_left = structured_grid[y-1][0];
                            let left = neighbouring_items
                                .iter()
                                .find(|(_, neighbours)| neighbours.iter().find(|neighbour| **neighbour == top_left).is_some())
                                .expect("expected neighbour not found")
                                .0;
                            let bottom = neighbouring_items
                                .iter()
                                .find(|(num, _)| *num != left)
                                .expect("expected neighbour not found")
                                .0;

                            structured_grid[y].push(left);
                            structured_grid[y].push(*item);
                            structured_grid[y+1].push(bottom);
                        }
                        0 => {
                            // has to insert only in front of element
                            if neighbouring_items.len() != 1 {
                                panic!("something unexpected happened");
                            }
                            structured_grid[y].push(neighbouring_items[0].0);
                            structured_grid[y].push(*item);
                        },
                        val if val == last_x && y == 1 => {
                            // has to insert behind element and in row above 
                            if neighbouring_items.len() != 2 {
                                panic!("something unexpected happened");
                            }

                            structured_grid[y].push(*item);

                            // find the element in the top left
                            let top_left = structured_grid[y-1][x-1];
                            let top = neighbouring_items
                                .iter()
                                .find(|(_num, neighbours)| neighbours.iter().find(|neighbour| **neighbour == top_left).is_some())
                                .expect("expected neighbour not found")
                                .0;
                            let right = neighbouring_items
                                .iter()
                                .find(|(num, _)| *num != top)
                                .expect("expected neighbour not found")
                                .0;

                            structured_grid[y-1].push(top);
                            structured_grid[y].push(right);
                        },
                        val if val == last_x && y == last_y => {
                            // has to insert behind element and in row below 
                            if neighbouring_items.len() != 2 {
                                panic!("something unexpected happened");
                            }

                            let bot_left = structured_grid[y+1][x-1];
                            let bottom = neighbouring_items
                                .iter()
                                .find(|(_num, neighbours)| neighbours.iter().find(|neighbour| **neighbour == bot_left).is_some())
                                .expect("expected neighbour not found")
                                .0;
                            let right = neighbouring_items
                                .iter()
                                .find(|(num, _)| *num != bottom)
                                .expect("expected neighbour not found")
                                .0;
                            structured_grid[y].push(*item);
                            structured_grid[y].push(right);
                            structured_grid[y+1].push(bottom);
                        },
                        val if val == last_x => {
                            // has to insert only behind of element
                            if neighbouring_items.len() != 1 {
                                panic!("something unexpected happened");
                            }

                            structured_grid[y].push(*item);
                            structured_grid[y].push(neighbouring_items[0].0);
                        },
                        _ if y == 1 => {
                            // has to insert only in row above
                            // and if there are leftovers, insert them
                            if neighbouring_items.len() != 1 {
                                panic!("something unexpected happened");
                            }

                            if !leftover_numbers.is_empty() && !leftover_neighbours.is_empty() {
                                // insert leftovers
                                let top = neighbouring_items[0].0;
                                let top_left = leftover_neighbours
                                    .iter()
                                    .find(|(_, neighbours)| neighbours.iter().find(|neighbour| **neighbour == top).is_some())
                                    .expect("expected neighbour not found")
                                    .0;
                                let left = leftover_neighbours
                                    .iter()
                                    .find(|(num, _)| *num != top_left)
                                    .expect("expected neighbour not found")
                                    .0;
                                let leftover_number = leftover_numbers[0];

                                structured_grid[y-1].push(top_left);
                                structured_grid[y].push(left);
                                structured_grid[y].push(leftover_number);

                                leftover_numbers.clear();
                                leftover_neighbours.clear();
                            }
                            
                            structured_grid[y].push(*item);
                            if let Some(vec) = structured_grid.get_mut(y-1) {
                                vec.push(neighbouring_items[0].0)
                            }
                        },
                        _ if y == last_y => {
                            // has to insert only in row below
                            if neighbouring_items.len() != 1 {
                                panic!("something unexpected happened");
                            }
                            structured_grid[y].push(*item);
                            if let Some(vec) = structured_grid.get_mut(y+1) {
                                vec.push(neighbouring_items[0].0)
                            }
                        },
                        _ => {
                            structured_grid[y].push(*item)
                        }
                    };
                }
            }

            // add corners
            let corners: Vec<(usize, &Vec<usize>)> = border_numbers
                .iter()
                .filter(|(_, neighbours)| neighbours.len() == 2)
                .map(|(num, neighbours)| (*num, neighbours))
                .collect();
            let top_left = corners
                .iter()
                .find(|(_, neighbours)| neighbours.iter().find(|neighbour| **neighbour == structured_grid[0][0]).is_some())
                .expect("top left corner not found")
                .0;
            let top_right = corners
                .iter()
                .find(|(_, neighbours)| neighbours.iter().find(|neighbour| *neighbour == structured_grid[0].iter().last().expect("top right corner adjacent not found")).is_some())
                .expect("top right corner not found")
                .0;
            let bottom_left = corners
                .iter()
                .find(|(_, neighbours)| neighbours.iter().find(|neighbour| **neighbour == structured_grid.iter().last().expect("row not found")[0]).is_some())
                .expect("bottom left corner not found")
                .0;
            let bottom_right = corners
                .iter()
                .find(|(num, _)| *num != top_left && *num != top_right && *num != bottom_left)
                .expect("bottom right corner not found")
                .0;

            structured_grid[0].insert(0, top_left);
            structured_grid[0].push(top_right);
            structured_grid.last_mut().expect("").insert(0, bottom_left);
            structured_grid.last_mut().expect("").push(bottom_right);
        }

        StructuredGrid { origin: Coordinate { x: 0, y: 0} , lights: structured_grid }
    }
}

impl StructuredGrid {
    pub fn orientate(&mut self, coordinates: Vec<(usize, Coordinate)>) {
        // orientate
        let mut i = 0;
        while coordinates
            .iter()
            .map(|(num, _)| (*num, self.find_coordinate(*num)))
            .collect::<Vec<(usize, Coordinate)>>()
            .to_vectors() != coordinates.to_vectors() {
            if i != 3 {
                i += 1;
                self.rotate();
            } else {
                self.flip();
                i = 0;
            }
        }

        // set origin
        let current_coordinates: (usize, Coordinate) = coordinates
            .iter()
            .map(|(num, _)| (*num, self.find_coordinate(*num)))
            .collect::<Vec<(usize, Coordinate)>>()
            .first()
            .expect("idk")
            .clone();
        let actual_coordinates: (usize, Coordinate) = coordinates
            .iter()
            .find(|(num, _)| *num == current_coordinates.0)
            .expect("idk")
            .clone();
        self.origin = Coordinate {
            x: actual_coordinates.1.x - current_coordinates.1.x,
            y: actual_coordinates.1.y - current_coordinates.1.y
        };
    }

    pub fn find_coordinate(&self, number: usize) -> Coordinate {
        let row: (usize, &Vec<usize>) = self.lights
            .iter()
            .enumerate()
            .find(|(_y, row)| row
                .iter()
                .find(|item| **item == number)
                .is_some())
            .expect("row not found");
        let y = row.0;
        let x = row.1
            .iter()
            .enumerate()
            .find(|(_x, item)| **item == number)
            .expect("item not found")
            .0;

        Coordinate { x: x + self.origin.x, y: y + self.origin.y }
    }

    fn rotate(&mut self) {
        let cols = self.lights.first().map_or(0, |row| row.len());

        let rotated: Vec<Vec<_>> = (0..cols)
            .map(|col| self.lights.iter().rev().map(|row| row[col]).collect())
            .collect();

        self.lights = rotated;
    }

    fn flip(&mut self) {
        self.lights.reverse();
    }
}

impl Vector {
    pub fn from_coordinates(origin_num: usize, origin_coordinate: Coordinate, dest_num: usize, dest_coordinate: Coordinate) -> Self {
        Self {
            origin: origin_num,
            dest: dest_num,
            x: dest_coordinate.x as isize - origin_coordinate.x as isize,
            y: dest_coordinate.y as isize - origin_coordinate.y as isize
        }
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

impl ToVectors for Vec<(usize, Coordinate)> {
    fn to_vectors(&self) -> Vec<Vector> {
        self
            .windows(2)
            .map(|pair| Vector::from_coordinates(pair[0].0, pair[0].1.clone(), pair[1].0, pair[1].1.clone()))
            .collect()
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
        assert_same_grid_up_to_orientation(expected, result);
    }

    #[test]
    fn to_structured_grid_5x5() {
        let lines = vec![
            "1-2,6", "2-3,7", "3-4,8", "4-5,9", "5-10",
            "6-7,11", "7-8,12", "8-9,13", "9-10,14", "10-15",
            "11-12,16", "12-13,17", "13-14,18", "14-15,19", "15-20",
            "16-17,21", "17-18,22", "18-19,23", "19-20,24", "20-25",
            "21-22", "22-23", "23-24", "24-25",
        ];
        let expected = vec![
            vec![1, 2, 3, 4, 5],
            vec![6, 7, 8, 9, 10],
            vec![11, 12, 13, 14, 15],
            vec![16, 17, 18, 19, 20],
            vec![21, 22, 23, 24, 25],
        ];

        let result = lines.to_grid().to_structured_grid().lights;
        assert_same_grid_up_to_orientation(expected, result);
    }

    fn assert_same_grid_up_to_orientation(expected: Vec<Vec<usize>>, result: Vec<Vec<usize>>) {
        let mut orientation = expected.clone();
        let size = orientation.len();
        let matches = (0..4).any(|_| {
            // Either neighbour of the starting corner can become the top edge.
            let reflected: Vec<Vec<_>> = orientation
                .iter()
                .map(|row| row.iter().rev().copied().collect())
                .collect();
            if result == orientation || result == reflected {
                return true;
            }

            orientation = (0..size)
                .map(|y| (0..size).map(|x| orientation[size - 1 - x][y]).collect())
                .collect();
            false
        });
        assert!(
            matches,
            "expected a rotation or reflection of {expected:?}, got {result:?}"
        );
    }

    // StructuredGrid::orientate
    #[test]
    fn orientate_orientation() {
        let mut structured_grid = StructuredGrid {
            origin: Coordinate { x: 0, y: 0 },
            lights: vec!(
                vec!(4,9,2),
                vec!(1,6,5),
                vec!(3,8,7),
            )
        };
        let coordinates = vec!(
            (1, Coordinate { x: 11, y: 20 }),
            (2, Coordinate { x: 10, y: 22 }),
            (3, Coordinate { x: 12, y: 20 }),
        );
        let expected_grid = vec!(
            vec!(4,1,3),
            vec!(9,6,8),
            vec!(2,5,7),
        );
        structured_grid.orientate(coordinates);
        let resulting_grid = structured_grid.lights;
        assert_eq!(expected_grid, resulting_grid);
    }

    #[test]
    fn orientate_origin() {
        let mut structured_grid = StructuredGrid {
            origin: Coordinate { x: 0, y: 0 },
            lights: vec!(
                vec!(4,9,2),
                vec!(1,6,5),
                vec!(3,8,7),
            )
        };
        let coordinates = vec!(
            (1, Coordinate { x: 11, y: 20 }),
            (2, Coordinate { x: 10, y: 22 }),
            (3, Coordinate { x: 12, y: 20 }),
        );
        let expected_origin = Coordinate { x: 10, y: 20 };
        structured_grid.orientate(coordinates);
        let resulting_origin = structured_grid.origin;
        assert_eq!(expected_origin, resulting_origin);
    }

    // StructuredGrid::find_coordinate
    #[test]
    fn find_coordinate() {
        let lights = vec!(
            vec!(4,1,3),
            vec!(9,6,8),
            vec!(2,5,7),
        );
        let structured_grid = StructuredGrid {
            origin: Coordinate { x: 10, y: 20 },
            lights
        };
        let expected = Coordinate {
            x: 12,
            y: 22
        };
        let result = structured_grid.find_coordinate(7);
        assert_eq!(expected, result);
    }

    // Vector::from_coordinates
    #[test]
    fn from_coordinates() {
        let origin_num = 1;
        let origin_coordinate = Coordinate { x: 0, y: 1 };
        let dest_num = 2;
        let dest_coordinate = Coordinate { x: 2, y: 0 };
        let expected = Vector {
            origin: origin_num,
            dest: dest_num,
            x: 2,
            y: -1,
        };
        let result = Vector::from_coordinates(origin_num, origin_coordinate, dest_num, dest_coordinate);
        assert_eq!(expected, result);
    }

    // to_vectors
    #[test]
    fn to_vectors() {
        let coordinates: Vec<(usize, Coordinate)> = vec!(
            (1, Coordinate { x: 11, y: 20 }),
            (2, Coordinate { x: 10, y: 22 }),
            (3, Coordinate { x: 12, y: 20 }),
        );
        let expected: Vec<Vector> = vec!(
            Vector {
                origin: 1,
                dest: 2,
                x: -1,
                y: 2,
            },
            Vector {
                origin: 2,
                dest: 3,
                x: 2,
                y: -2,
            },
        );
        let result = coordinates.to_vectors();
        assert_eq!(expected, result);
    }

    // StructuredGrid::rotate
    #[test]
    fn rotate() {
        let mut structured_grid = StructuredGrid {
            origin: Coordinate { x: 0, y: 0 },
            lights: vec!(
                vec!(4,1,3),
                vec!(9,6,8),
                vec!(2,5,7),
            )
        };
        let expected = vec!(
            vec!(2,9,4),
            vec!(5,6,1),
            vec!(7,8,3),
        );
        structured_grid.rotate();
        let result = structured_grid.lights;
        assert_eq!(expected, result);
    }

    // StructuredGrid::flip
    #[test]
    fn flip() {
        let mut structured_grid = StructuredGrid {
            origin: Coordinate { x: 0, y: 0 },
            lights: vec!(
                vec!(4,1,3),
                vec!(9,6,8),
                vec!(2,5,7),
            )
        };
        let expected = vec!(
            vec!(2,5,7),
            vec!(9,6,8),
            vec!(4,1,3),
        );
        structured_grid.flip();
        let result = structured_grid.lights;
        assert_eq!(expected, result);
    }
}
