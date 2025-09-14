use itertools::Itertools;

use crate::{error::Error, rosalind::RosalindData};

pub fn long(input: &str) -> Result<String, Error> {

    let data: RosalindData = input.parse()?;
    for x in data.iter()
            .map(|(_, dna)| dna )
            .combinations(2)
    {
        println!("{:?}", x);
    }

    Ok(String::new())
}


#[cfg(test)]
mod test {
    use super::long;

    #[test]
    fn test_long() {
        let input = ">Rosalind_56\n\
                ATTAGACCTG\n\
                >Rosalind_57\n\
                CCTGCCGGAA\n\
                >Rosalind_58\n\
                AGACCTGCCG\n\
                >Rosalind_59\n\
                GCCGGAATAC\n";
        assert_eq!(long(input).unwrap(), "ATTAGACCTGCCGGAATAC");
    }
}

