use crate::error::Error;
use crate::codon_table::rna_codon_to_aa;


pub fn prot(rna: &str) -> Result<String, Error> {
    let mut result = String::new();
    for chunk in rna.as_bytes().chunks_exact(3) {
        let codon = std::str::from_utf8(chunk)?;
        let aa = rna_codon_to_aa(codon)?;
        if aa.is_none() {
            break;
        }
        result.push(aa.unwrap());
    }
    Ok(result)
}


#[cfg(test)]
mod test {

    #[test]
    fn test_prot() {
        let rna = "AUGGCCAUGGCGCCCAGAACUGAGAUCAAUAGUACCCGUAUUAACGGGUGA";
        assert_eq!(
            super::prot(rna).unwrap().as_str(),
            "MAMAPRTEINSTRING"
        )
    }

	#[test]
	fn test_stop() {
        let rna = "UAAAUGGCCAUGGCGCCCAGAACUGAGAUCAAUAGUACCCGUAUUAACGGG";
        assert_eq!(
            super::prot(rna).unwrap().as_str(),
            ""
        )
	}
}