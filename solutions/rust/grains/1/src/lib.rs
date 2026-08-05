
pub fn square(s: u32) -> u64 {
    let  x: u64 = 2;
    if s==1 {
       s as u64
    }else {
        x.pow(s-1)
    }
}

pub fn total() -> u64 {
    let  x: u64 = 2;
    let  x=x.pow(63);
    x-1+x
    
    
}
