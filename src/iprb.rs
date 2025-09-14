

pub fn iprb(d: u32, h: u32, r:u32) -> f64 {
    let pop: u32 = d + h + r;
    let combinations = rcomb(pop, 2);
    // d = homozygous dominant, h = heterozygous, r = homozygous recessive
    // counts for each combination
    let dd = (d * (d-1)) as f64 * 1.0;
    let hh = (h * (h-1)) as f64 * 0.75;
    let rr = (r * (r-1)) as f64 * 0.0;
    let dh = (d * h * 2) as f64 * 1.0;
    let hr = (h * r * 2) as f64 * 0.5;
    let dr = (d * r * 2) as f64 * 1.0;

    ( dd + hh + rr + dh + hr + dr ) / combinations as f64
}

fn rcomb(n: u32, k: u32) -> u32 {
    if k >= n {return 0;}
    (n-k+1..=n).fold(1, u32::saturating_mul)
}


#[cfg(test)]
mod test {

    #[test]
    pub fn test_rcomb() {
        assert_eq!(super::rcomb(6, 2), 30)
    }

    #[test]
    pub fn test() {
        let res = super::iprb(2, 2, 2);
        assert!((res - 0.78333f64).abs() < 0.001f64);
    }
}

