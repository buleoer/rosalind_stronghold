use std::str::FromStr;


#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Parsing error.")]
    ParsingError(#[from] nom::error::Error<String>),
}




#[derive(Debug,PartialEq)]
pub enum ProteinMotifPart{
    Proteins(String),
    Either(String),
    AnyExcept(char),
}

impl ProteinMotifPart {
    pub(self) fn to_regex(&self) -> String {
        match self {
            ProteinMotifPart::Proteins(s) => s.to_string(),
            ProteinMotifPart::Either(s) => format!("[{}]", &s),
            ProteinMotifPart::AnyExcept(c) => format!("[^{}]", c),
        }
    }
}


#[derive(Debug)]
pub struct ProteinMotif(Vec<ProteinMotifPart>);

impl ProteinMotif {
    pub fn to_regex(&self) -> String {
        self.0.iter()
            .map(ProteinMotifPart::to_regex)
            .collect()
    }
}

impl FromStr for ProteinMotif {
    type Err = crate::error::Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        parser::parse(s).or_else(|e| Err(crate::error::Error::ProteinMotifParsingError(e)))
    }
}


mod parser {
    use nom::branch::alt;
    use nom::combinator::{all_consuming, map};
    use nom::{Finish, IResult};
    use nom::bytes::complete::take_while1;
    use nom::character::complete::{char, satisfy};
    use nom::sequence::delimited;
    use nom::multi::fold_many1;

    use super::{ProteinMotif, ProteinMotifPart};
    use super::Error;

    // a protein motif is represented by a shorthand as follows:
    //  [XY] means "either X or Y" and {X} means "any amino acid except X."
    //  For example, the N-glycosylation motif is written as N{P}[ST]{P}.

    fn parse_protein(input: &str) -> IResult<&str, &str> {
        take_while1(|c| (c >= 'A') && (c <= 'Z'))(input)
    }

    fn parse_either(input: &str) -> IResult<&str, &str> {
        delimited(
            char('['),
            parse_protein,
            char(']')
        )(input)
    }

    fn parse_any_except(input: &str) -> IResult<&str, char> {
        delimited(
            char('{'),
            satisfy(|c| (c >= 'A') && (c <= 'Z')),
            char('}')
        )(input)
    }

    fn parse_protein_motif(input: &str) -> IResult<&str, Vec<ProteinMotifPart>> {
        fold_many1(
            alt((
                map(parse_protein, |s| ProteinMotifPart::Proteins(s.to_string())),
                map(parse_either, |s| ProteinMotifPart::Either(s.to_string())),
                map(parse_any_except, |c| ProteinMotifPart::AnyExcept(c)),
            )),
            Vec::new,
            |mut acc, item| {
                acc.push(item);
                acc
            }
        )(input)
    }

    pub(super) fn parse(input: &str) -> Result<ProteinMotif, Error> {
        Ok(
            all_consuming(
                map(
                    parse_protein_motif,
                    |v| ProteinMotif(v)
                )
            )(input)
            .finish()
            .map_err(|e| {
                nom::error::Error::new(e.input.to_owned(), e.code)
            })
            .and_then(|(_, motif)| Ok(motif))?
        )
    }


    #[cfg(test)]
    mod test {
        use super::ProteinMotifPart;

        #[test]
        fn test_parse_protein_shorthand() {
            assert_eq!(
                super::parse_protein_motif("N{P}[ST]{P}"),
                Ok(("", 
                    vec![
                        ProteinMotifPart::Proteins("N".to_string()),
                        ProteinMotifPart::AnyExcept('P'),
                        ProteinMotifPart::Either("ST".to_string()),
                        ProteinMotifPart::AnyExcept('P'),
                    ]
                ))
            );
        }
    }
}




