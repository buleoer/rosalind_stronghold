

use crate::{error::Error, rosalind::RosalindData};


pub fn gc(input: &str) -> Result<(String, f64), Error> {
    let data: RosalindData = input.parse()?;
    let mut res: (String, f64) = (String::new(), 0.0);
    for (label, dna) in data.iter() {
        let percent = calculate_dna_cg_percent(dna)?;
        if percent > res.1 {
            res = (label.clone(), percent);
        }
    }
    Ok(res)
}

fn calculate_dna_cg_percent(dna: &str) -> Result<f64, Error> {
    let dna_len = dna.len();
    let mut cg_count = 0u32;
    for c in dna.chars() {
        match c {
            'C'|'G' => cg_count += 1,
            'A'|'T' => (),
            _ => return Err(Error::InvalidDNABase(c))
        }
    }
    Ok(cg_count as f64 / dna_len as f64 * 100.0)
}


#[cfg(test)]
mod test {

    #[test]
    fn test_calculate_cg_percent() {
        assert_eq!(super::calculate_dna_cg_percent("ATCG").unwrap(), 50.0);
        assert_eq!(super::calculate_dna_cg_percent("ATATATAT").unwrap(), 0.0);
    }

    #[test]
    pub fn test() {
        let input = ">Rosalind_6404\n\
                CCTGCGGAAGATCGGCACTAGAATAGCCAGAACCGTTTCTCTGAGGCTTCCGGCCTTCCC\n\
                TCCCACTAATAATTCTGAGG\n\
                >Rosalind_5959\n\
                CCATCGGTAGCGCATCCTTAGTCCAATTAAGTCCCTATCCAGGCGCTCCGCCGAAGGTCT\n\
                ATATCCATTTGTCAGCAGACACGC\n\
                >Rosalind_0808\n\
                CCACCCTCGTGGTATGGCTAGGCATTCAGGAACCGGAGAACGCTTCAGACCAGCCCGGAC\n\
                TGGGAACCTGCGGGCAGTAGGTGGAAT\n";
        let (label, percent) = super::gc(input).unwrap();
        assert_eq!(label, "Rosalind_0808".to_string());
        assert!((percent - 60.919540).abs() < 0.001f64);
    }
}

