
pub fn find_substring_positions(s: &str, t: &str) -> Vec<usize> {
    let mut positions: Vec<usize> = Vec::new();
    let mut start_pos: usize = 0;
    while let Some(pos) = s[start_pos..].find(t) {
        positions.push(pos + start_pos + 1);
        start_pos += pos + 1;
    }
    positions
}


#[cfg(test)]
mod tests {

    #[test]
    fn test() {
        assert_eq!(
            super::find_substring_positions("GATATATGCATATACTT", "ATAT"),
            vec![2, 4, 10]
        );
    }
}

