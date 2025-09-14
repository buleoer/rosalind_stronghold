
use crate::error::Error;
use crate::rosalind::RosalindData;


pub fn lcsm(input: &str) -> Result<String, Error> {
    let data: RosalindData = input.parse()?;
    let res = find_largest_dna_substring(&data)?;
    Ok(res)
}

fn find_largest_dna_substring(data: &RosalindData) -> Result<String, Error> {
    let (_, first_dna) = data.iter().nth(0).ok_or(Error::NoData)?;
    let mut found = "";
    for i in 0..=first_dna.len()-2 {
        for j in i+2..=first_dna.len() {
            let substring_to_check = &first_dna[i..j];
            if substring_to_check.len() > found.len() {
                if data.iter().skip(1).all(|(_label, dna)| dna.contains(&substring_to_check)) {
                    found = substring_to_check;
                }
            }
        }
    }
    Ok(found.to_string())
}


#[cfg(test)]
mod test {

    #[test]
    fn test_lcsm() {
        let input = ">Rosalind_1\n\
                    GATTACA\n\
                    >Rosalind_2\n\
                    TAGACCA\n\
                    >Rosalind_3\n\
                    ATACA\n";
        let res = super::lcsm(input).unwrap();
        assert!(
            res == "TA"
            || res == "AC"
        );
    }
}
