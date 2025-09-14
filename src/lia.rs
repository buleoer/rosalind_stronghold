


pub fn lia(k: usize, n: usize) -> f32 {
    0.0
}


#[cfg(test)]
mod test {

    #[test]
    fn test_lia() {
        let res = super::lia(2, 1);
        assert!((res - 0.684).abs() < 0.001);
    }
}

