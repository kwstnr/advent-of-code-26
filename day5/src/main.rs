fn main() {
    println!("Hello, world!");
}

struct Microwave {
    display: String,
    button_set: Vec<Button>
}

enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Oct,
    Backspace
}

#[cfg(test)]
mod test {
    use super::*;
}
