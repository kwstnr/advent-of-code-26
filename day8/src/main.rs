fn main() {
    let mut seed = Seed::new("hqrnpjkg");
    let password_start = 1244;
    let password_len = 16;

    seed.extend_to_len(password_start + password_len);
    let password = seed.get_password(password_start, password_len);
    println!("[PART 1] password = {:?}", password);
}

struct Seed {
    seed: String
}

impl Seed {
    pub fn new(seed: &str) -> Self {
        Self { seed: seed.to_string() }
    }

    pub fn extend_to_len(&mut self, len: usize) {
        panic!("not implemented");
    }

    pub fn get_password(&self, password_start: usize, password_len: usize) -> &str {
        panic!("not implemented");
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn extend_to_len_1() {
        let mut seed = Seed::new("abcde");
        let expected = "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc";
        seed.extend_to_len(68);
        assert_eq!(expected, seed.seed);
    }

    #[test]
    fn get_password() {
        let seed = Seed::new("abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc");
        let password_start = 60;
        let password_len = 8;
        let expected = "dceacbed";
        let result = seed.get_password(password_start, password_len);
        assert_eq!(expected, result);
    }
}
