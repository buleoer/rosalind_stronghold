use std::ops::Deref;
use std::str::FromStr;


#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Parsing error.")]
    ParsingError(#[from] nom::error::Error<String>),
}


#[derive(Debug)]
pub struct Fasta(Vec<(String, String)>);

impl FromStr for Fasta {
    type Err = crate::error::Error;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        parser::parse(input).or_else(|e| Err(crate::error::Error::FASTAParsingError(e)))
    }
}

impl Deref for Fasta {
    type Target = Vec<(String, String)>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

mod parser {
    use nom::{Finish, IResult};
    use nom::bytes::complete::{is_not, tag};
    use nom::combinator::all_consuming;
    use nom::multi::fold_many1;
    use nom::sequence::{delimited, pair, terminated};
    use nom::character::complete::{line_ending, not_line_ending};

    use super::{Error, Fasta};

    fn parse_label(input: &str) -> IResult<&str, &str> {
        delimited(
            tag(">"),
            not_line_ending,
            line_ending
        )(input)
    }

    // Parses one or more lines of DNA and concatenate them
    fn parse_data(input: &str) -> IResult<&str, String> {
        fold_many1(
            terminated(
                is_not(">\n"),
                line_ending
            ),
            String::new,
            |data, line| data + line
        )(input)
    }

    fn parse_fasta(input: &str) -> IResult<&str, Vec<(String, String)>> {
        fold_many1(
            pair(
                parse_label,
                parse_data
            ),
            Vec::new,
            |mut v, (label, dna)| {
                v.push((label.to_string(), dna));
                v
            }
        )(input)
    }

    pub (super) fn parse(input: &str) -> Result<Fasta, Error> {
        Ok(
            all_consuming(
                parse_fasta
            )(input)
            .finish()
            .map_err(|e| {
                nom::error::Error::new(e.input.to_owned(), e.code)
            })
            .and_then(|(_, result)| Ok(Fasta(result)))?
        )
    }

    #[cfg(test)]
    mod test {
        #[test]
        fn test_parse_label_ok() {
            assert_eq!(
                super::parse_label(">sp|P20840|SAG1_YEAST Alpha-agglutinin OS=Saccharomyces cerevisiae (strain ATCC 204508 / S288c) OX=559292 GN=SAG1 PE=1 SV=20\n"),
                Ok(("", "sp|P20840|SAG1_YEAST Alpha-agglutinin OS=Saccharomyces cerevisiae (strain ATCC 204508 / S288c) OX=559292 GN=SAG1 PE=1 SV=20"))
            );
        }

        #[test]
        fn test_parse_data_ok() {
            let adn = "CCTGCGGAAGATCGGCACTAGAATA\n\
                    GCCAGAACCGTTTCTCTGAGGCTTCCGGCCTTCCC\n\
                    TCCCACTAATAATTCTGAGG\n";
            assert_eq!(
                super::parse_data(adn),
                Ok(("", "CCTGCGGAAGATCGGCACTAGAATAGCCAGAACCGTTTCTCTGAGGCTTCCGGCCTTCCCTCCCACTAATAATTCTGAGG".to_string()))
            );
        }

        #[test]
        fn parse_ok() {
            let input = ">Rosalind_1\n\
                        ATCCAGCT\n\
                        >Rosalind_2\n\
                        GGGCAACT\n\
                        >Rosalind_3\n\
                        ATGGATCT\n\
                        >Rosalind_4\n\
                        AAGCAACC\n";
            let fasta = super::parse(input).unwrap();
            assert_eq!(
                fasta.0,
                vec!(
                    ("Rosalind_1".to_string(), "ATCCAGCT".to_string()),
                    ("Rosalind_2".to_string(), "GGGCAACT".to_string()),
                    ("Rosalind_3".to_string(), "ATGGATCT".to_string()),
                    ("Rosalind_4".to_string(), "AAGCAACC".to_string()),
                )
            );
        }
        
    }
}

