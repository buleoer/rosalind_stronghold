use crate::error::Error;

use crate::rosalind::RosalindData;

type AdjacencyList = Vec<(String, String)>;

pub fn grph(input: &str) -> Result<AdjacencyList, Error> {
    let data: RosalindData = input.parse()?;
    Ok(get_adjacency_list(&data, 3))
}

pub fn get_adjacency_list(input: &RosalindData, k: usize) -> AdjacencyList {
    let mut adj_list = AdjacencyList::new();
    input.iter().for_each(|(label1, dna1)| {
        input.iter().for_each(|(label2, dna2)| {
            if !label1.eq(label2) {
                if right(dna1, k).eq(left(dna2, k)) {
                    adj_list.push((label1.to_string(), label2.to_string()))
                }
            }
        });
    });
    adj_list
}

fn left<'a>(s: &'a str, k: usize) -> &'a str {
    &s[..k]
}

fn right<'a>(s: &'a str, k: usize) -> &'a str {
    &s[s.len()-k..]
}


#[cfg(test)]
mod test {

    use super::{left, right, grph};

    #[test]
    fn test_grph() {
        let input = ">Rosalind_0498\n\
                    AAATAAA\n\
                    >Rosalind_2391\n\
                    AAATTTT\n\
                    >Rosalind_2323\n\
                    TTTTCCC\n\
                    >Rosalind_0442\n\
                    AAATCCC\n\
                    >Rosalind_5013\n\
                    GGGTGGG\n";
        let res = grph(input).unwrap();
        assert_eq!(res.len(), 3);
        assert!(res.iter().any(|(l1, l2)| l1.eq("Rosalind_0498") && l2.eq("Rosalind_2391")));
        assert!(res.iter().any(|(l1, l2)| l1.eq("Rosalind_0498") && l2.eq("Rosalind_0442")));
        assert!(res.iter().any(|(l1, l2)| l1.eq("Rosalind_2391") && l2.eq("Rosalind_2323")));
    }


    #[test]
    fn test_left_ok() {
        assert_eq!(left("123456789", 5), "12345");
    }

    #[test]
    fn test_right_ok() {
        assert_eq!(right("123456789", 5), "56789");
    }

    #[test]
    #[should_panic]
    fn test_left_out_of_bounds() {
        left("123", 5);
    }


}