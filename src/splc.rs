use crate::error::Error;
use crate::prot::prot;
use crate::rna::rna;
use crate::rosalind::RosalindData;


pub fn splc(s: &str) -> Result<String, Error> {
    let input: RosalindData = s.parse()?;
    let mut iter = input.iter();
    let x = iter.next();
    let mut dna = x.ok_or(Error::NoData)?.1.to_owned();
    for intron in iter {
        remove_substring(&mut dna, &intron.1);
    }
    let rna = rna(&dna)?;
    let prot = prot(&rna)?;
    Ok(prot)
}

fn remove_substring(s: &mut String, substr: &str) {
    while let Some(pos) = s.find(substr) {
        s.replace_range(pos..pos + substr.len(), "");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_remove_substring() {
        let mut s = "ATCGATCGATCG".to_string();
        remove_substring(&mut s, "ATCG");
        assert_eq!(s, "".to_string());

        let mut s = "ATCGATCGATCG".to_string();
        remove_substring(&mut s, "ATCGA");
        assert_eq!(s, "TCGATCG".to_string());

        let mut s = "ATCGATCGATCG".to_string();
        remove_substring(&mut s, "CGATCGAT");
        assert_eq!(s, "ATCG".to_string());

        let mut s = "ATCGATCGATCG".to_string();
        remove_substring(&mut s, "AAA");
        assert_eq!(s, "ATCGATCGATCG".to_string());
    }

    #[test]
    fn test_splc() {
        let input = ">Rosalind_10\n\
            ATGGTCTACATAGCTGACAAACAGCACGTAGCAATCGGTCGAATCTCGAGAGGCATATGGTCACATGATCGGTCGAGCGTGTTTCAAAGTTTGCGCCTAG\n\
            >Rosalind_12\n\
            ATCGGTCGAA\n\
            >Rosalind_15\n\
            ATCGGTCGAGCGTGT\n";
        assert_eq!(
            splc(input).unwrap(),
            "MVYIADKQHVASREAYGHMFKVCA"
        );
    }
}

