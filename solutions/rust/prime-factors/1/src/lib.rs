pub fn factors(n: u64) -> Vec<u64> {
    let mut v = Vec::new();
    let mut d = 2;
    let mut n =n ;
    loop {

        if n%d==0 {
            v.push(d);
            n/=d;
        }else   {
            d+=1;
        }
        if n==1{
            break;
        }
    }

    v
}
