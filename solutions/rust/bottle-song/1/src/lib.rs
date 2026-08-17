pub fn recite(start_bottles: u32, take_down: u32) -> String {
let mut s =String::new() ;
let mut e =0 ;
for i in (0..start_bottles).rev()  {
    e+=1;
    match i {
        10=>{
            s.push_str("Ten green bottles hanging on the wall,\n
            Ten green bottles hanging on the wall,\n
            And if one green bottle should accidentally fall,\n
            There'll be nine green bottles hanging on the wall.");
        }
        9=>{
            s.push_str("Nine green bottles hanging on the wall,\n
            Nine green bottles hanging on the wall,\n
            And if one green bottle should accidentally fall,\n
            There'll be nine green bottles hanging on the wall.");
        }
        8=>{
            s.push_str("Eight green bottles hanging on the wall,\n
            Eight green bottles hanging on the wall,\n
            And if one green bottle should accidentally fall,\n
            There'll be nine green bottles hanging on the wall.");
        }
        7=>{
           s.push_str("Seven green bottles hanging on the wall,\n
            Seven green bottles hanging on the wall,\n
            And if one green bottle should accidentally fall,\n
            There'll be nine green bottles hanging on the wall.");
        }
        6=>{
            s.push_str("Six green bottles hanging on the wall,\n
            Six green bottles hanging on the wall,\n
            And if one green bottle should accidentally fall,\n
            There'll be nine green bottles hanging on the wall.");
        }
        5=>{
            s.push_str("Five green bottles hanging on the wall,\n
            Five green bottles hanging on the wall,\n
            And if one green bottle should accidentally fall,\n
            There'll be nine green bottles hanging on the wall.");
        }
        4=>{
            s.push_str("Four green bottles hanging on the wall,\n
            Four green bottles hanging on the wall,\n
            And if one green bottle should accidentally fall,\n
            There'll be nine green bottles hanging on the wall.");
        }
        3=>{
            s.push_str("Three green bottles hanging on the wall,\n
            Three green bottles hanging on the wall,\n
            And if one green bottle should accidentally fall,\n
            There'll be nine green bottles hanging on the wall.");
        }
        2=>{
            s.push_str("Two green bottles hanging on the wall,\n
            Two green bottles hanging on the wall,\n
            And if one green bottle should accidentally fall,\n
            There'll be nine green bottles hanging on the wall.");
        }
        1=>{
            s.push_str("One green bottles hanging on the wall,\n
            One green bottles hanging on the wall,\n
            And if one green bottle should accidentally fall,\n
            There'll be nine green bottles hanging on the wall.");
        }
        _=>{
            println!("no fount");
        }
    }
    if e==take_down {
        break;
    }
}

s
}
