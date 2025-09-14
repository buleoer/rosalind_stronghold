
pub fn fib(n: u32, k:u32) -> u32 {
    let mut c1: u32 = 1;
    let mut c2: u32 = 1;
    let mut c: u32 = 0;
    if n <= 2 {
        return 1;
    }
    for _ in 3..=n {
        c = k * c1 + c2;
        c1 = c2;
        c2 = c
    }
    c
}

#[cfg(test)]
mod test {
    #[test]
    fn test() {
        assert_eq!(super::fib(5, 3), 19);
    }
}