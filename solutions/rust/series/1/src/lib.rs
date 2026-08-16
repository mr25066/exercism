pub fn series(digits: &str, len: usize) -> Vec<String> {
    let mut m = Vec::new();
    if digits.is_empty() {
        return m;
    }else if len>digits.len() {
        return m;
    }
    for i in 0..=digits.len()-len {
        let mut s =String::new() ;
        for k in 0..len  {
            if let Some(c) = digits.chars().nth(i+k) {
                s.push(c);
            }
        }
        m.push(s);
    }

    m
}
