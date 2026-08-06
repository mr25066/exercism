pub fn egg_count(display_value: u32) -> usize {
    let mut h = 0;
    let mut f =display_value ;
    loop {
        if f<=0 {
            break 
        }
        if f%2==1 {
            h+=1;
            f=f/2;
            print!("{}",f);
        }else {
            f/=2
        }
        

    }
    h
}
