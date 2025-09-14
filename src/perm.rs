
use crate::error::Error;


pub struct Perm {
    pub permutation_count: u32,
    pub permutation_list: Vec<Box<[u32]>>,
}


pub fn perm(n: u32) -> Result<Perm, Error> {
    let permutation_count = factorial(n).unwrap();
    let mut permutation_list: Vec<Box<[u32]>> = Vec::with_capacity(permutation_count as usize);
    let mut a: Vec<u32> = (0..n).collect();
    generate(&mut permutation_list, n as usize, &mut a);
    Ok(Perm{
        permutation_count,
        permutation_list,
    })
}


// Heap's algorithm
//  https://en.wikipedia.org/wiki/Heap%27s_algorithm
fn generate(perms: &mut Vec<Box<[u32]>>, k: usize, a: &mut [u32]) {
    if k == 1 {
        println!("{:?}", a);
        let new_elem = Box::from(&a[..]);
        perms.push(new_elem);
    } else {
        generate(perms, k - 1, a);
        for i in 0..k - 1 {
            if k % 2 == 0 {
                a.swap(i, k - 1);
            } else {
                a.swap(0, k - 1);
            }
            generate(perms, k - 1, a);
        }
    }
}


fn factorial(n: u32) -> Result<u32, Error> {
    let mut result: u32 = 1;
    for i in 1..=n {
        result = result.checked_mul(i).ok_or(Error::Overflow)?;
    }
    Ok(result)
}


#[cfg(test)]
mod tests {

    #[test]
    fn test_perm() {
        let mut p = super::perm(3).unwrap();
        assert_eq!(p.permutation_count, 6);

        assert_eq!(p.permutation_list.len(), 6);
        p.permutation_list.sort();
        assert_eq!(p.permutation_list.get(0).unwrap(), &Box::from([0, 1, 2]));
        assert_eq!(p.permutation_list.get(5).unwrap(), &Box::from([2, 1, 0]));
    }
}

