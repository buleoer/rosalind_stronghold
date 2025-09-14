use std::str::FromStr;
use std::{collections::HashMap, error::Error};
use regex_lite::Regex;

use crate::fasta::Fasta;
use crate::protein_motif::ProteinMotif;    

type Output = HashMap<String, Vec<usize>>;


pub fn mprt(input: &str, motif_to_find: &str) -> Result<Output, Box<dyn Error>> {
    let motif_regex_str = ProteinMotif::from_str(motif_to_find)?.to_regex();
    let protein_shorthand_regex = Regex::new(&motif_regex_str)?;

    let mut res = Output::new();
    for line in input.lines() {
        let protein_name = line;
        let protein = get_protein(get_base_protein_name(protein_name))?;
        let occurrences = find_occurrences(&protein, &protein_shorthand_regex);
        res.insert(protein_name.to_owned(), occurrences);
    }
    
    Ok(res)
}


fn find_occurrences(haystack: &str, needle: &Regex) -> Vec<usize> {
    let mut result: Vec<usize> = Vec::new();
    let mut start_position: usize = 0;
    while start_position < haystack.len() {
        if let Some(mat) = needle.find(&haystack[start_position..]) {
            result.push(mat.start() + start_position + 1);
            start_position += mat.start() + 1;
        } else {
            break;
        }
    }
    result
}


fn get_base_protein_name<'a>(protein_name: &'a str) -> &'a str {
    protein_name.split('_').nth(0).unwrap_or(protein_name)
}

// todo (maybe): async reqwest
fn get_protein(protein_name: &str) -> Result<String, Box<dyn Error>> {
    let url = format!("https://rest.uniprot.org/uniprotkb/{}.fasta", protein_name);
    let s = reqwest::blocking::get(url)?.text()?;
    let fasta = Fasta::from_str(&s)?;
    let (_ident, protein) = fasta.iter().nth(0).ok_or("No data!")?;   // assuming only one protein
    Ok(protein.to_owned())
}


#[cfg(test)]
mod test {
    use std::collections::HashMap;

    #[test]
    fn test_get_protein_ok() {
        assert_eq!(
            super::get_protein("A2Z669").unwrap(),
            "MRASRPVVHPVEAPPPAALAVAAAAVAVEAGVGAGGGAAAHGGENAQPRGVRMKDPPGAP\
            GTPGGLGLRLVQAFFAAAALAVMASTDDFPSVSAFCYLVAAAILQCLWSLSLAVVDIYAL\
            LVKRSLRNPQAVCIFTIGDGITGTLTLGAACASAGITVLIGNDLNICANNHCASFETATA\
            MAFISWFALAPSCVLNFWSMASR".to_string()
        );
    }

    #[test]
    fn test_mprt() {
        let input = "A2Z669\n\
                    B5ZC00\n\
                    P07204_TRBM_HUMAN\n\
                    P20840_SAG1_YEAST\n";
        assert_eq!(
            super::mprt(input, "N{P}[ST]{P}").unwrap(),
            HashMap::from([
                ("A2Z669".to_string(), vec![]),
                ("B5ZC00".to_string(), vec![85, 118, 142, 306, 395]),
                ("P07204_TRBM_HUMAN".to_string(), vec![47, 115, 116, 382, 409]),
                ("P20840_SAG1_YEAST".to_string(), vec![79, 109, 135, 248, 306, 348, 364, 402, 485, 501, 614]),
            ])
        );
    }
}

