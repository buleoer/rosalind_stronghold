

// Aminoacids

use strum_macros::EnumIter;

#[derive(Debug, PartialEq, Eq, Hash, EnumIter)]
pub enum AA {
    A,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    K,
    L,
    M,
    N,
    P,
    Q,
    R,
    S,
    T,
    V,
    W,
    Y,
}


impl TryFrom<char> for AA {
    type Error = crate::error::Error;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'A' => Ok(AA::A),
            'C' => Ok(AA::C),
            'D' => Ok(AA::D),
            'E' => Ok(AA::E),
            'F' => Ok(AA::F),
            'G' => Ok(AA::G),
            'H' => Ok(AA::H),
            'I' => Ok(AA::I),
            'K' => Ok(AA::K),
            'L' => Ok(AA::L),
            'M' => Ok(AA::M),
            'N' => Ok(AA::N),
            'P' => Ok(AA::P),
            'Q' => Ok(AA::Q),
            'R' => Ok(AA::R),
            'S' => Ok(AA::S),
            'T' => Ok(AA::T),
            'V' => Ok(AA::V),
            'W' => Ok(AA::W),
            'Y' => Ok(AA::Y),
            _ => Err(crate::error::Error::InvalidAminoAcid(c)),
        }
    }
}

impl Into<char> for AA {
    fn into(self) -> char {
        match self {
            AA::A => 'A',
            AA::C => 'C',
            AA::D => 'D',
            AA::E => 'E',
            AA::F => 'F',
            AA::G => 'G',
            AA::H => 'H',
            AA::I => 'I',
            AA::K => 'K',
            AA::L => 'L',
            AA::M => 'M',
            AA::N => 'N',
            AA::P => 'P',
            AA::Q => 'Q',
            AA::R => 'R',
            AA::S => 'S',
            AA::T => 'T',
            AA::V => 'V',
            AA::W => 'W',
            AA::Y => 'Y',
        }
    }
}

pub fn get_aa_weight(aa: AA) -> Option<f64> {
    match aa {
        AA::A => Some(71.03711),
        AA::C => Some(103.00919),
        AA::D => Some(115.02694),
        AA::E => Some(129.04259),
        AA::F => Some(147.06841),
        AA::G => Some(57.02146),
        AA::H => Some(137.05891),
        AA::I => Some(113.08406),
        AA::K => Some(128.09496),
        AA::L => Some(113.08406),
        AA::M => Some(131.04049),
        AA::N => Some(114.04293),
        AA::P => Some(97.05276),
        AA::Q => Some(128.05858),
        AA::R => Some(156.10111),
        AA::S => Some(87.03203),
        AA::T => Some(101.04768),
        AA::V => Some(99.06841),
        AA::W => Some(186.07931),
        AA::Y => Some(163.06333),
    }
}

