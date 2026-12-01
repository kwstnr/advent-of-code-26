use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <file_path>", args[0]);
        std::process::exit(1);
    }
    let file_path = &args[1];
    let file_content = std::fs::read_to_string(file_path).expect("Failed to read the file");

    let ids = read_ids(file_content);

    let most_common_ids = find_n_most_common_ids(3, ids);
    println!("multiplied ids: {:?}", most_common_ids);

    let result = ids.iter().product();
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
    ids
}


#[cfg(test)]
mod tests {
    use crate::find_n_most_common_ids;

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
}

