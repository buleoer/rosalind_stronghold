use crate::error::Error;
use crate::utils::aa::{get_aa_weight, AA};


pub fn prtm(protein: &str) -> Result<f64, Error> {
    let mut weight: f64 = 0.0;
    for c in protein.chars() {
        weight += get_aa_weight(AA::try_from(c)?).ok_or(Error::InvalidAminoAcid(c))?;
    }
    Ok(weight)
}


#[cfg(test)]
mod tests {
    
    #[test]
    fn test_prtm() {
        let protein = "SKADYEK";
        let weight = super::prtm(protein).unwrap();
        assert!((weight - 821.392).abs() < 0.001f64);

    }
}

