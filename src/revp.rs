use crate::{error::Error, rosalind::RosalindData};



pub fn revp(s: &str) -> Result<Vec<(u32, u32)>, Error> {
    let data: RosalindData = s.parse()?;
    let dna = &data.iter().nth(0).ok_or(Error::NoData)?.1;
    Ok(find_palindromes(dna.as_str()))
}


fn find_palindromes(input: &str) -> Vec<(u32, u32)> {
    let mut result: Vec<(u32, u32)> = Vec::new();
    if input.len() < 4 {
        return result;
    }
    // let bs = input.as_bytes();
    for ptr1 in 0..input.len() - 3 {
        for ptr2 in (ptr1 + 3..input.len()).step_by(2) {
            if is_complement_palindrome(&input[ptr1..ptr2 + 1]) {
                result.push((ptr1 as u32 + 1, (ptr2 - ptr1 + 1) as u32));
            }
        }
    }
    result
}

fn is_complement_palindrome(s: &str) -> bool {
    if s.len() == 0 {
        return true;
    }
    let bs = s.as_bytes();
    let mut ptr1: usize = 0;
    let mut ptr2: usize = s.len() - 1;
    while ptr1 < ptr2 {
        if complement_char(bs[ptr1]) != bs[ptr2] {
            return false;
        }
        ptr1 += 1;
        ptr2 -= 1;
    }
    true
}    

fn complement_char(c: u8) -> u8 {
    match c {
        b'A' => b'T',
        b'T' => b'A',
        b'C' => b'G',
        b'G' => b'C',
        _ => c,
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_complement_palindrome() {
        assert_eq!(is_complement_palindrome(""), true);
        assert_eq!(is_complement_palindrome("A"), true);
        assert_eq!(is_complement_palindrome("GA"), false);
        assert_eq!(is_complement_palindrome("GAC"), true);
        assert_eq!(is_complement_palindrome("GATA"), false);
        assert_eq!(is_complement_palindrome("GATATC"), true);
    }

    #[test]
    fn test_revp() {
        let input = ">Rosalind_24\n\
                TCAATGCATGCGGGTCTATATGCAT\n";
        let mut result = revp(input).unwrap();
        result.sort();
        let mut expected = vec![(4, 6), (5, 4), (6, 6), (7, 4), (17, 4), (18, 4), (20, 6), (21, 4)];
        expected.sort();
        assert_eq!(result, expected);
    }

}
