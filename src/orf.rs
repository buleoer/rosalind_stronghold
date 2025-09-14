
use std::collections::HashSet;
use std::fmt::Display;

use crate::codon_table::STOP_CODONS;
use crate::revc::revc;
use crate::rna::rna;

const START_CODON: &str = "AUG";

#[derive(Debug)]
pub enum Error {
    ErrorORF(Box<dyn std::error::Error>),
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Error: {:?}", self)
    }
}

impl <E: std::error::Error + 'static> From<E> for Error {
    fn from(e: E) -> Self {
        Error::ErrorORF(Box::new(e))
    }
}


pub fn orf(input: &str) -> Result<Vec<String>, Error> {
    let mut res = get_orf_sequences(&rna(input)?);
    res.append(&mut get_orf_sequences(&rna(&revc(input)?)?));
    Ok(res)
}

fn get_orf_sequences(input: &str) -> Vec<String> {
    let mut res: HashSet<String> = HashSet::new();
    let mut start_pos: usize = 0;

    loop {
        if let Some((_left, right)) = &input[start_pos..].split_once(START_CODON) {

            // Find the first stop codon in "right"
            let mut stop_codon_found = false;
            let mut stop_codon_pos: usize = 0;
            STOP_CODONS.with(|stop_codons| {
                stop_codons.iter().for_each(|stop_codon| {
                    if let Some(pos) = right.find(stop_codon) {
                        if !stop_codon_found || pos < stop_codon_pos {
                            stop_codon_found = true;
                            stop_codon_pos = pos;
                        }
                    }
                })
            });

            if stop_codon_found {
                let mut orf = "M".to_string();  // AA corresponding to the start codon
                orf.push_str(&right[..stop_codon_pos]);
                res.insert(orf);
            } else {
                break;
            }

        } else {
            break;
        }

        start_pos += 3;
    }
    res.into_iter().collect()
}


#[cfg(test)]
mod test {

    #[test]
    fn test() {
        assert_eq!(
            super::orf("AGCCATGTAGCTAACTCAGGTTACATGGGGATGACCCCGCGACTTGGATTAGAGTCTCTTTTGGAATAAGCCTGAATGATCCGAGTAGCATCTCAG")
                .unwrap().sort(),
            vec![
                "MLLGSFRLIPKETLIQVAGSSPCNLS".to_string(),
                "M".to_string(),
                "MGMTPRLGLESLLE".to_string(),
                "MTPRLGLESLLE".to_string()
            ].sort()
        );
    }
}

