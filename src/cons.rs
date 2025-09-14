use std::{cmp::max, collections::HashMap, ops::Index};
use strum::IntoEnumIterator;
use strum_macros::EnumIter;

use crate::{error::Error, rosalind::RosalindData};


#[derive(Debug, PartialEq, Eq, Hash, EnumIter)]
pub enum DNABase {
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

type Profile = HashMap<DNABase, Vec<usize>>;
type Consensus = Vec<DNABase>;

impl Index<DNABase> for Profile {
    type Output = Vec<usize>;

    fn index(&self, index: DNABase) -> &Self::Output {
        &self.get(&index).unwrap()
    }
}


pub fn cons(input: &str) -> Result<(Profile, Consensus), Error> {
    let data: RosalindData = input.parse()?;

    let profile = calculate_profile(&data)?;
    let cons = calculate_consensus(&profile);
    Ok((profile, cons))
}


fn calculate_profile(input: &RosalindData) -> Result<Profile, Error> {
    let mut profile: Profile = HashMap::new();
    let size = input.iter().nth(0).ok_or(Error::NoData)?.1.len();
    DNABase::iter().for_each(|dna_base| {
        profile.insert(dna_base, vec![0; size]);
    });

    for (_, dna) in input.iter() {
        for (i, c) in dna.chars().enumerate() {
            let dna_base = DNABase::try_from(c)?;
            profile.get_mut(&dna_base).ok_or(Error::InvalidDNABase(dna_base.into()))?[i] += 1;
        }
    };

    Ok(profile)
}

fn calculate_consensus(profile: &Profile) -> Consensus {
    let a = &profile[DNABase::A];
    let c = &profile[DNABase::C];
    let g = &profile[DNABase::G];
    let t = &profile[DNABase::T];
    let mut cons: Consensus = Vec::new();
    for i in 0..a.len() {
        cons.push(most_frequent(a[i], c[i], g[i], t[i]))
    }
    cons
}


fn most_frequent(count_a: usize, count_c: usize, count_g: usize, count_t: usize) -> DNABase {
    if max(count_a, count_c) >= max(count_g, count_t) {
        if count_a >= count_c { DNABase::A } else { DNABase::C }
    } else {
        if count_g >= count_t { DNABase::G } else { DNABase::T }
    }
}



#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use super::DNABase;

    #[test]
    fn test() {
        let input = ">Rosalind_1\n\
                ATCCAGCT\n\
                >Rosalind_2\n\
                GGGCAACT\n\
                >Rosalind_3\n\
                ATGGATCT\n\
                >Rosalind_4\n\
                AAGCAACC\n\
                >Rosalind_5\n\
                TTGGAACT\n\
                >Rosalind_6\n\
                ATGCCATT\n\
                >Rosalind_7\n\
                ATGGCACT\n";

        assert_eq!(
            super::cons(input).unwrap(),
            (
                HashMap::from([
                    (DNABase::A, vec![5, 1, 0, 0, 5, 5, 0, 0]),
                    (DNABase::C, vec![0, 0, 1, 4, 2, 0, 6, 1]),
                    (DNABase::G, vec![1, 1, 6, 3, 0, 1, 0, 0]),
                    (DNABase::T, vec![1, 5, 0, 0, 0, 1, 1, 6]),
                ]),
                vec![
                    DNABase::A,
                    DNABase::T,
                    DNABase::G,
                    DNABase::C,
                    DNABase::A,
                    DNABase::A,
                    DNABase::C,
                    DNABase::T,
                ]
            )
        );
    }
}


