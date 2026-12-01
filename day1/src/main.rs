use std::{collections::HashMap, env};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <file_path>", args[0]);
        std::process::exit(1);
    }
    let file_path = &args[1];
    let file_content = std::fs::read_to_string(file_path).expect("Failed to read the file");

    let ids = read_ids(file_content);

    let most_common_ids = find_n_most_common_ids(3, ids.clone());
    println!("most common ids: {:?}", most_common_ids);

    let result: u64 = most_common_ids.into_iter().map(u64::from).product();
    println!("result: {:?}", result);

    let least_common_ids = find_n_least_common_ids(3, ids.clone());
    println!("least common ids: {:?}", least_common_ids);

    let result: u64 = least_common_ids.into_iter().map(u64::from).product();
    println!("result: {:?}", result);
}

fn read_ids(content: String) -> Vec<u16> {
    content
        .lines()
        .map(|line| match line.trim().parse() {
            Ok(num) => num,
            Err(_) => panic!()
        })
        .collect::<Vec<u16>>()
}

fn find_n_most_common_ids(n: u8, ids: Vec<u16>) -> Vec<u16> {
    let mut hash_map = HashMap::new();
    for id in ids {
        hash_map.entry(id).and_modify(|counter| *counter += 1).or_insert(1);
    }

    let mut sorted_ids = hash_map.into_iter().collect::<Vec<(u16, i32)>>();
    sorted_ids.sort_by_key(|(_id, amount)| *amount);
    sorted_ids.reverse();

    let mut most_common_ids: Vec<u16> = vec!();
    for index in 0..n {
        let index: usize = index.into();
        if index >= sorted_ids.len() {
            continue;
        }
        let id: (u16, i32) = sorted_ids[index];
        most_common_ids.push(id.0);
    }
    most_common_ids.sort();
    most_common_ids
}

fn find_n_least_common_ids(n: u8, ids: Vec<u16>) -> Vec<u16> {
    let mut hash_map = HashMap::new();
    for id in ids {
        hash_map.entry(id).and_modify(|counter| *counter += 1).or_insert(1);
    }

    let mut sorted_ids = hash_map.into_iter().collect::<Vec<(u16, i32)>>();
    sorted_ids.sort_by_key(|(_id, amount)| *amount);

    let mut least_common_ids: Vec<u16> = vec!();
    for index in 0..n {
        let index: usize = index.into();
        if index >= sorted_ids.len() {
            continue;
        }
        let id: (u16, i32) = sorted_ids[index];
        least_common_ids.push(id.0);
    }
    least_common_ids.sort();
    least_common_ids
}

#[cfg(test)]
mod tests {
    use super::*;

    // find n most common ids
    #[test]
    fn find_n_most_common_ids_given_test_input() {
        let n: u8 = 3;
        let ids: Vec<u16> = vec!{
            57,
            57,
            55,
            57,
            76,
            78,
            57,
            45,
            43,
            78,
            43,
            76,
            43,
            78,
            57,
            45,
            57,
            76,
            43,
            43,
            76,
        };

        let result = find_n_most_common_ids(n, ids);

        let expected: Vec<u16> = vec!(43, 57, 76);

        assert_eq!(result, expected);
    }

    // find n most common ids
    #[test]
    fn find_n_least_common_ids_given_test_input() {
        let n: u8 = 3;
        let ids: Vec<u16> = vec!{
            57,
            57,
            55,
            57,
            76,
            78,
            57,
            45,
            43,
            78,
            43,
            76,
            43,
            78,
            57,
            45,
            57,
            76,
            43,
            43,
            76,
        };

        let result = find_n_least_common_ids(n, ids);

        let expected: Vec<u16> = vec!(45, 55, 78);

        assert_eq!(result, expected);
    }
}

