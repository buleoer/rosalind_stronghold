use std::collections::HashMap;
use std::ops::Deref;
use std::str::FromStr;


#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Parsing error.")]
    ParsingError(#[from] nom::error::Error<String>),
}


#[derive(Debug)]
pub struct RosalindData<'a> {
    _data: Vec<(String, String)>,
    _map: HashMap<&'a str, usize>,
}

impl<'a> RosalindData<'a> {
    pub fn new(data: Vec<(String, String)>) -> Self {
        let mut n = Self{
            _data: data,
            _map: HashMap::new(),
        };
        for (i, (label, _)) in n._data.iter().enumerate() {
            n._map.insert(label, i);
        }
        n
    }

    pub fn get_by_label(&self, label: &str) -> Option<&String> {
        self._map.get(label).map(|i| &self._data[*i].1)
    }
}

impl<'a> FromStr for RosalindData<'a> {
    type Err = crate::error::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        parser::parse(s).or_else(move |e| Err(crate::error::Error::RosalindParsingError(e)))
    }
}

impl Deref for RosalindData {
    type Target = Vec<(String, String)>;
    fn deref(&self) -> &Self::Target {
        &self._data
    }
}

mod parser {
    use nom::{Finish, IResult};
    use nom::bytes::complete::{is_a, tag};
    use nom::combinator::{all_consuming, map};
    use nom::multi::fold_many1;
    use nom::sequence::{delimited, pair, terminated};
    use nom::character::complete::{digit1, line_ending};

    use super::{RosalindData, Error};
    
    fn parse_label(input: &str) -> IResult<&str, String> {
        delimited(
            tag(">Rosalind_"),
            map(digit1, |v: &str| format!("Rosalind_{}", v)),
            line_ending
        )(input)
    }

    // Parses one or more lines of DNA and concatenate them
    fn parse_dna(input: &str) -> IResult<&str, String> {
        fold_many1(
            terminated(
                is_a("ACGT"),
                line_ending
            ),
            String::new,
            |dna, dna_line| dna + dna_line
        )(input)
    }

    fn parse_rosalind(input: &str) -> IResult<&str, Vec<(String, String)>> {
        fold_many1(
            pair(
                parse_label,
                parse_dna
            ),
            Vec::new,
            |mut hm, (label, dna)| {
                hm.push((label, dna));
                hm
            }
        )(input)
    }

    pub (super) fn parse(input: &str) -> Result<RosalindData, Error> {
        Ok(
            all_consuming(
                parse_rosalind
            )(input)
            .finish()
            .map_err(|e| {
                nom::error::Error::new(e.input.to_owned(), e.code)
            })
            .and_then(|(_, result)| Ok(RosalindData(result)))?
        )
    }

    #[cfg(test)]
    mod test {

        #[test]
        fn test_parse_label_ok() {
            assert_eq!(
                super::parse_label(">Rosalind_0000\n"),
                Ok(("", "Rosalind_0000".to_string()))
            );
        }

        #[test]
        fn test_parse_dna_ok() {
            let adn = "CCTGCGGAAGATCGGCACTAGAATA\n\
                    GCCAGAACCGTTTCTCTGAGGCTTCCGGCCTTCCC\n\
                    TCCCACTAATAATTCTGAGG\n";
            assert_eq!(
                super::parse_dna(adn),
                Ok(("", "CCTGCGGAAGATCGGCACTAGAATAGCCAGAACCGTTTCTCTGAGGCTTCCGGCCTTCCCTCCCACTAATAATTCTGAGG".to_string()))
            );
        }

        #[test]
        fn parse_rosalind_ok() {
            let input = ">Rosalind_1\n\
                        ATCCAGCT\n\
                        >Rosalind_2\n\
                        GGGCAACT\n\
                        >Rosalind_3\n\
                        ATGGATCT\n\
                        >Rosalind_4\n\
                        AAGCAACC\n";
            assert_eq!(
                super::parse_rosalind(input),
                Ok(("", vec!(
                    ("Rosalind_1".to_string(), "ATCCAGCT".to_string()),
                    ("Rosalind_2".to_string(), "GGGCAACT".to_string()),
                    ("Rosalind_3".to_string(), "ATGGATCT".to_string()),
                    ("Rosalind_4".to_string(), "AAGCAACC".to_string()),
                )))
            );
        }
        
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rosalind_iterator() {
        let input = ">Rosalind_1\n\
                    AAAAAA\n\
                    >Rosalind_2\n\
                    CCCCCC\n\
                    >Rosalind_3\n\
                    TTTTTT\n";
        let data: RosalindData = input.parse().unwrap();
        let mut iter = data.iter();
        let item = iter.next().unwrap();
        assert_eq!(*item.0, "Rosalind_1".to_string());
    }
}
