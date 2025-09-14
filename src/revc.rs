use crate::error::Error;


pub fn revc(dna: &str) -> Result<String, Error> {
    let mut result = String::new();
    for c in dna.chars().rev() {
        match c {
            'A' => result.push('T'),
            'T' => result.push('A'),
            'C' => result.push('G'),
            'G' => result.push('C'),
            _ => return Err(Error::InvalidDNABase(c)),
        }
    }
    Ok(result)
}


#[cfg(test)]
mod test {
    
    #[test]
    fn test() {
        assert_eq!(
            super::revc("AAAACCCGGT").unwrap(),
            "ACCGGGTTTT"
        );
    }
}

