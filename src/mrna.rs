use std::error::Error;


pub fn mrna(protein: &str) -> Result<u32, Box<dyn Error>> {
    let codon_count_per_aa = crate::codon_table::codon_count_per_aa();
    let mut acc = 1u32;
    for c in protein.chars() {
        let codon_count = codon_count_per_aa.get(&c).ok_or("Invalid AA!")?;
        acc *= *codon_count % 1_000_000;
    }
    let codon_count = codon_count_per_aa.get(&'-').ok_or("Invalid AA!")?;
    acc *= *codon_count % 1_000_000;
    Ok(acc)
}


#[cfg(test)]
mod test {

    #[test]
    fn test(){
        assert_eq!(
            super::mrna("MA").unwrap(),
            12
        );
    }
}

