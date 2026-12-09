use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

use super::{Coordinate, Instruction};

const EPSILON: f64 = 1e-9;

#[derive(Clone)]
struct Equation<'a> {
    terms: BTreeMap<&'a str, f64>,
    x: f64,
    y: f64,
}

pub(super) fn find(target: &str, instructions: &HashMap<String, Vec<Instruction>>) -> Coordinate {
    let mut equations = Vec::new();
    let mut by_point = HashMap::<&str, Vec<usize>>::new();
    let mut groups: Vec<_> = instructions.iter().collect();
    groups.sort_unstable_by_key(|(owner, _)| *owner);

    for (owner, choices) in groups {
        for instruction in choices {
            let mut terms = BTreeMap::<&str, f64>::new();
            let mut add = |id, coefficient| *terms.entry(id).or_default() += coefficient;
            let (x, y) = match instruction {
                Instruction::At(coordinate) => {
                    add(owner, 1.0);
                    (coordinate.x as f64, coordinate.y as f64)
                }
                Instruction::From(offset, base) => {
                    add(owner, 1.0);
                    add(base, -1.0);
                    (offset.x as f64, offset.y as f64)
                }
                Instruction::Between(first, second) => {
                    add(owner, 2.0);
                    add(first, -1.0);
                    add(second, -1.0);
                    (0.0, 0.0)
                }
                Instruction::Reflect { midpoint, endpoint } => {
                    add(owner, 1.0);
                    add(midpoint, -2.0);
                    add(endpoint, 1.0);
                    (0.0, 0.0)
                }
            };
            terms.retain(|_, coefficient| *coefficient != 0.0);
            for &point in terms.keys() {
                by_point.entry(point).or_default().push(equations.len());
            }
            equations.push(Equation { terms, x, y });
        }
    }

    // Walk outward from the target to collect the equations that can affect it.
    let mut related = Vec::new();
    let mut seen_equations = HashSet::new();
    let mut seen_points = HashSet::from([target]);
    let mut points = vec![target];
    while let Some(point) = points.pop() {
        for &index in by_point.get(point).into_iter().flatten() {
            if seen_equations.insert(index) {
                related.push(index);
                for &neighbor in equations[index].terms.keys() {
                    if seen_points.insert(neighbor) {
                        points.push(neighbor);
                    }
                }
            }
        }
    }

    // Seed the queue with one-point equations and substitute each new coordinate.
    let mut known = HashMap::new();
    let mut queue = VecDeque::new();
    for &index in &related {
        queue_coordinate(&equations[index], &mut known, &mut queue);
    }
    while let Some(point) = queue.pop_front() {
        if point == target {
            let (x, y) = known[point];
            return integral_coordinate(target, x, y);
        }
        let (x, y) = known[point];
        for &index in &by_point[point] {
            let row = &mut equations[index];
            if let Some(coefficient) = row.terms.remove(point) {
                row.x -= coefficient * x;
                row.y -= coefficient * y;
                queue_coordinate(row, &mut known, &mut queue);
            }
        }
    }

    // Eliminate every other variable before the target. A target pivot then
    // gives its coordinates even if some other points remain undetermined.
    let mut pivots = HashMap::<&str, Equation<'_>>::new();
    for index in related {
        let mut row = equations[index].clone();
        row.terms
            .retain(|_, coefficient| coefficient.abs() >= EPSILON);
        while let Some(pivot) = row
            .terms
            .keys()
            .copied()
            .find(|&point| point != target)
            .or_else(|| row.terms.first_key_value().map(|(&point, _)| point))
        {
            let coefficient = row.terms.remove(pivot).unwrap();
            if pivot == target {
                return integral_coordinate(target, row.x / coefficient, row.y / coefficient);
            }
            if let Some(previous) = pivots.get(pivot) {
                for (&point, &value) in &previous.terms {
                    *row.terms.entry(point).or_default() -= coefficient * value;
                }
                row.terms
                    .retain(|_, coefficient| coefficient.abs() >= EPSILON);
                row.x -= coefficient * previous.x;
                row.y -= coefficient * previous.y;
            } else {
                for value in row.terms.values_mut() {
                    *value /= coefficient;
                }
                row.x /= coefficient;
                row.y /= coefficient;
                pivots.insert(pivot, row);
                break;
            }
        }
    }

    panic!("the equations do not determine {target}");
}

fn queue_coordinate<'a>(
    row: &Equation<'a>,
    known: &mut HashMap<&'a str, (f64, f64)>,
    queue: &mut VecDeque<&'a str>,
) {
    if row.terms.len() == 1 {
        let (&point, &coefficient) = row.terms.first_key_value().unwrap();
        if let std::collections::hash_map::Entry::Vacant(entry) = known.entry(point) {
            entry.insert((row.x / coefficient, row.y / coefficient));
            queue.push_back(point);
        }
    }
}

fn integral_coordinate(target: &str, x: f64, y: f64) -> Coordinate {
    assert!(
        (x - x.round()).abs() < 1e-6 && (y - y.round()).abs() < 1e-6,
        "{target} did not resolve to integer coordinates: ({x}, {y})"
    );
    Coordinate::new(x.round() as isize, y.round() as isize)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ToInstructions;

    #[test]
    fn determines_target_without_solving_every_point() {
        let instructions = vec![
            "HVQP is between GHRCRD and JVC",
            "HVQP is between JVC and X",
            "TC is -341,+280 from GHRCRD",
            "TC is between A and B",
            "A is at 11658,14539",
            "B is +0,+0 from A",
        ]
        .to_instructions();

        // HVQP and JVC remain unknown after the two midpoint equations cancel.
        assert_eq!(find("X", &instructions), Coordinate::new(11999, 14259));
    }
}
