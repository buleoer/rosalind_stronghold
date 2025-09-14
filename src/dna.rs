
use crate::error::Error;


#[derive(Debug)]
#[cfg_attr(test, derive(PartialEq))]
pub struct DnaCount {
    a: u32,
    c: u32,
    g: u32,
    t: u32,
}

impl DnaCount {
    pub(self) fn from_dna(dna: &str) -> Result<Self, Error> {
        let mut a: u32 = 0;
        let mut c: u32 = 0;
        let mut g: u32 = 0;
        let mut t: u32 = 0;
        for nuc in dna.chars() {
            match nuc {
                'A' => { a += 1; }
                'C' => { c += 1; }
                'G' => { g += 1; }
                'T' => { t += 1; }
                _ => { return Err(Error::InvalidDNABase(nuc)); }
            }
        };
        Ok(Self { a, c, g, t })
    }
}

pub fn dna(dna: &str) -> Result<DnaCount, Error> {
    DnaCount::from_dna(dna)
}


#[cfg(test)]
mod test {
    
    #[test]
    fn test() {
        assert_eq!(
            super::dna("AGCTTTTCATTCTGACTGCAACGGGCAATATGTCTCTGTGTGGATTAAAAAAAGAGTGTCTGATAGCAGC")
                .unwrap(),
            super::DnaCount{a: 20, c: 12, g: 17, t: 21}
        );
    }
}
