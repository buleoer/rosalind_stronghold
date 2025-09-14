use itertools::Itertools;

/*
Algorithm:

create pairs of (values, index) 
5 1 4 2 3
1 2 3 4 5

sort the pairs by values
1 2 3 4 5
2 4 5 3 1

Find longest increasing contiguous subsequence in indices
2 4 5

return corresponding values
1 2 3

Find longest decreasing contiguous subsequence in indices
5 3 1

return corrsponding values, in reverse order
5 4 3
*/

pub fn lgis(_n: usize, a: &[usize]) -> (Vec<usize>, Vec<usize>) {
    let mut i: usize = 0;

    // create pairs of (values, index) 
    let mut tmp = a.iter().map(|x| {
        i += 1;
        (*x, i)
    }).collect::<Vec<_>>();
    //println!("1 - {:?}", &tmp);

    // sort the pairs by values
    tmp.sort_by(|(x, _), (y, _)| x.cmp(y));
    //println!("2 - {:?}", &tmp);

    // Find longest increasing subsequence in indexes
    let (from, to) = find_longest_increasing_subsequence(&tmp);
    let inc = (from..=to).map(|i| tmp.get(i).unwrap().0).collect::<Vec<_>>();
    //println!("inc = {:?}", &inc);

    let (from, to) = find_longest_decreasing_subsequence(&tmp);
    let dec = (from..=to).rev().map(|i| tmp.get(i).unwrap().0).collect::<Vec<_>>();
    //println!("dec = {:?}", &inc);

    (inc, dec)
}

// Returns the position (start, end) of the longest contiguous increasing subsequence
fn find_longest_increasing_subsequence(data: &Vec<(usize, usize)>) -> (usize, usize) {
    find_longuest_sequence(data, |x, y| x < y)
}

// Returns the position (start, end) of the longest contiguous decreasing subsequence
fn find_longest_decreasing_subsequence(data: &Vec<(usize, usize)>) -> (usize, usize) {
    find_longuest_sequence(data, |x, y| x > y)
}

fn find_longuest_sequence(data: &Vec<(usize, usize)>, fcmp: impl Fn(usize, usize) -> bool) -> (usize, usize) {
    let mut max_len = 0;
    let mut max_index = (0usize, 0usize);

    let mut current_len = 1;
    let mut current_index = (0usize, 0usize);

    for (i, ((_, i1), (_, i2))) in data.into_iter().tuple_windows().enumerate() {
        if fcmp(*i1, *i2) {
            current_len += 1;
            current_index.1 = i + 1;
            if current_len > max_len {
                max_len = current_len;
                max_index = current_index;
            }
        }
        else {
            current_len = 1;
            current_index = (i+1, i+1);
        }
    }

    max_index
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lgis() {
        assert_eq!(
            lgis(5, &[5, 1, 4, 2, 3]),
            (vec![1, 2, 3], vec![5, 4, 3])
        );
    }
}

