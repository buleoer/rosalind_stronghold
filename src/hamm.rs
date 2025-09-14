
pub fn hamm(s1: &str, s2: &str) -> u32 {
    s1.chars().zip(s2.chars())
        .fold(0, |acc, (c1, c2)| if c1 == c2 {acc} else {acc+1})
}


#[cfg(test)]
mod test {

    #[test]
    pub fn test() {
        assert_eq!(super::hamm("GAGCCTACTAACGGGAT", "CATCGTAATGACGGCCT"), 7);
    }
}

