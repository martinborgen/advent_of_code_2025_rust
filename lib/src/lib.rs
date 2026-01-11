#![allow(dead_code)]
#![allow(unused_variables)]

/// reads a file in to a 2d-vector of chars. Panics if `std::fs::read_to_string()` panics.
pub fn read_to_2d_char_vec(path: &str) -> Vec<Vec<char>> {
    let out: Vec<Vec<char>> = std::fs::read_to_string(path)
        .expect("error reading file")
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    out
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test() {
        todo!()
    }
}
