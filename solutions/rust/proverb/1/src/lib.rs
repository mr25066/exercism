pub fn build_proverb(list: &[&str]) -> String {
    let mut s = String::new();
    if list.is_empty() {
        return s;
    }
    let mut  act = "";

    for i in 0..list.len()-1 {
        let sig = list[i+1];
         act = list[i] ;

        s.push_str(&format!("For want of a {act} the {sig} was lost.\n"));
    }
    act=list[0];
    s.push_str(&format!("And all for the want of a {act}."));
    println!("{s}");


    s
}
