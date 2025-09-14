use std::collections::HashMap;

use crate::error::Error;


type RNACodonTable = HashMap<&'static str, Option<char>>;

thread_local! {
    static RNA_CODON_TABLE: RNACodonTable = RNACodonTable::from([
        ("UUU", Some('F')),
        ("UUC", Some('F')),
        ("UUA", Some('L')),
        ("UUG", Some('L')),
        ("UCU", Some('S')),
        ("UCC", Some('S')),
        ("UCA", Some('S')),
        ("UCG", Some('S')),
        ("UAU", Some('Y')),
        ("UAC", Some('Y')),
        ("UAA", None),
        ("UAG", None),
        ("UGU", Some('C')),
        ("UGC", Some('C')),
        ("UGA", None),
        ("UGG", Some('W')),
        ("CUU", Some('L')),
        ("CUC", Some('L')),
        ("CUA", Some('L')),
        ("CUG", Some('L')),
        ("CCU", Some('P')),
        ("CCC", Some('P')),
        ("CCA", Some('P')),
        ("CCG", Some('P')),
        ("CAU", Some('H')),
        ("CAC", Some('H')),
        ("CAA", Some('Q')),
        ("CAG", Some('Q')),
        ("CGU", Some('R')),
        ("CGC", Some('R')),
        ("CGA", Some('R')),
        ("CGG", Some('R')),
        ("AUU", Some('I')),
        ("AUC", Some('I')),
        ("AUA", Some('I')),
        ("AUG", Some('M')),
        ("ACU", Some('T')),
        ("ACC", Some('T')),
        ("ACA", Some('T')),
        ("ACG", Some('T')),
        ("AAU", Some('N')),
        ("AAC", Some('N')),
        ("AAA", Some('K')),
        ("AAG", Some('K')),
        ("AGU", Some('S')),
        ("AGC", Some('S')),
        ("AGA", Some('R')),
        ("AGG", Some('R')),
        ("GUU", Some('V')),
        ("GUC", Some('V')),
        ("GUA", Some('V')),
        ("GUG", Some('V')),
        ("GCU", Some('A')),
        ("GCC", Some('A')),
        ("GCA", Some('A')),
        ("GCG", Some('A')),
        ("GAU", Some('D')),
        ("GAC", Some('D')),
        ("GAA", Some('E')),
        ("GAG", Some('E')),
        ("GGU", Some('G')),
        ("GGC", Some('G')),
        ("GGA", Some('G')),
        ("GGG", Some('G')),
    ]);
    pub static STOP_CODONS: Vec<&'static str> = get_stop_codons();
}


pub fn rna_codon_to_aa(rna_codon: &str) -> Result<Option<char>, Error> {
    RNA_CODON_TABLE.with(|tbl|{
        let aa = tbl.get(rna_codon).ok_or(Error::InvalidRNACodon(rna_codon.to_owned()))?;
        Ok(*aa)
    })
}

pub fn get_stop_codons() -> Vec<&'static str> {
    RNA_CODON_TABLE.with(|tbl| {
        tbl.iter()
            .filter(|(_, aa)| aa.is_none())
            .map(|(codon, _)| *codon)
            .collect()
    })
}


pub fn codon_count_per_aa() -> HashMap<char, u32> {
    RNA_CODON_TABLE.with(|tbl| {
        let mut res: HashMap<char, u32> = HashMap::new();
        for (_codon, aa) in tbl {
            let aa = aa.unwrap_or('-');
            if let Some(v) = res.get_mut(&aa) {
                *v += 1;
            } else {
                res.insert(aa, 1);
            }
        }
        res
    })
}


#[cfg(test)]
mod test {

    #[test]
    fn test_rna_codon_to_aa() {
        assert_eq!(super::rna_codon_to_aa("GUG").unwrap().unwrap(), 'V');
        assert_eq!(super::rna_codon_to_aa("UAG").unwrap(), Option::None);
        assert!(super::rna_codon_to_aa("ZZZ").is_err());
    }

    #[test]
    fn test_codon_count_per_aa() {
        let hm = super::codon_count_per_aa();
        assert_eq!(hm.get(&'F'), Some(&2u32));
        assert_eq!(hm.get(&'-'), Some(&3u32));
    }
}