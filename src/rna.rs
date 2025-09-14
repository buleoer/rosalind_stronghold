
use crate::error::Error;


pub fn rna(dna: &str) -> Result<String, Error> {
    let mut result = String::new();
    for c in dna.chars() {
        match c {
            'A' | 'C' | 'G' => result.push(c),
            'T' => result.push('U'),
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
            super::rna("GATGGAACTTGACTACGTAAATT").unwrap(),
            "GAUGGAACUUGACUACGUAAAUU"
        );
    }
}
