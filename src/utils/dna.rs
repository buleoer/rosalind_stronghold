use strum_macros::EnumIter;


#[derive(Debug, PartialEq, Eq, Hash, EnumIter)]
pub (crate) enum DNABase {
    A,
    C,
    G,
    T,
}


impl TryFrom<char> for DNABase {
    type Error = crate::error::Error;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'A' => Ok(DNABase::A),
            'C' => Ok(DNABase::C),
            'G' => Ok(DNABase::G),
            'T' => Ok(DNABase::T),
            _ => Err(crate::error::Error::InvalidDNABase(c)),
        }
    }
}

impl Into<char> for DNABase {
    fn into(self) -> char {
        match self {
            DNABase::A => 'A',
            DNABase::C => 'C',
            DNABase::G => 'G',
            DNABase::T => 'T',
        }
    }
}

