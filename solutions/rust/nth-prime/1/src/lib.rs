
fn primo(n:u32)->bool{
    if n<2{
        return false;
    }
    for i in 2..=n.isqrt(){
        if n%i==0{
            return false;
        }

    }
    true
}
pub fn nth(n: u32) -> u32 {
    let mut ps = 0;

    for i in 2.. {
        if primo(i) {
            if ps == n {
                return i;
            }
            ps += 1;
        }
    }

    unreachable!()
}
