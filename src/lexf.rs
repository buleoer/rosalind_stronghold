use crate::error::Error;

pub fn lexf(s: &str, n: u32) -> Result<Vec<String>, Error> {
    let alphabet_size = s.len() as usize;

    let mut s = s.chars().collect::<Vec<_>>();
    s.sort();

    let mut result: Vec<String> = Vec::new();
    
    let mut counters = vec![0; n as usize];
    loop {
        result.push(counters.iter().map(|&i| s[i]).collect::<String>());
        if !increment_counters(&mut counters, alphabet_size) {
            break;
        }
    }

    Ok(result)
}

fn increment_counters(counters: &mut Vec<usize>, alphabet_size: usize) -> bool {
    let mut i: i32 = counters.len() as i32 - 1;
    while i >= 0 {
        if counters[i as usize] < alphabet_size - 1 {
            counters[i as usize] += 1;
            return true;
        } else {
            counters[i as usize] = 0;
            i -= 1;
        }
    }
    false
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_increment_counters() {
        let mut counters: Vec<usize> = vec![0, 1, 1];
        assert!(increment_counters(&mut counters, 3));
        assert_eq!(counters, vec![0, 1, 2]);
        assert!(increment_counters(&mut counters, 3));
        assert_eq!(counters, vec![0, 2, 0]);

        let mut counters: Vec<usize> = vec![2, 2, 1];
        assert!(increment_counters(&mut counters, 3));
        assert_eq!(counters, vec![2, 2, 2]);
        assert_eq!(increment_counters(&mut counters, 3), false);
    }

    #[test]
    fn test_lexf() {
        assert_eq!(
            lexf("ACGT", 2).unwrap(),
            vec![
                "AA".to_string(),
                "AC".to_string(),
                "AG".to_string(),
                "AT".to_string(),
                "CA".to_string(),
                "CC".to_string(),
                "CG".to_string(),
                "CT".to_string(),
                "GA".to_string(),
                "GC".to_string(),
                "GG".to_string(),
                "GT".to_string(),
                "TA".to_string(),
                "TC".to_string(),
                "TG".to_string(),
                "TT".to_string()
            ]
        );
    }
}

