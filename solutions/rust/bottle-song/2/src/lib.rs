pub fn recite(start_bottles: u32, take_down: u32) -> String {
    let mut s = String::new();
    let mut e = 0;
    for i in (0..start_bottles + 1).rev() {
        e += 1;
        match i {
            10 => {
                s.push_str(
                    "Ten green bottles hanging on the wall,\n\
Ten green bottles hanging on the wall,\n\
And if one green bottle should accidentally fall,\n\
There'll be nine green bottles hanging on the wall.\n\n",
                );
            }
            9 => {
                s.push_str(
                    "Nine green bottles hanging on the wall,\n\
Nine green bottles hanging on the wall,\n\
And if one green bottle should accidentally fall,\n\
There'll be eight green bottles hanging on the wall.\n\n",
                );
            }
            8 => {
                s.push_str(
                    "Eight green bottles hanging on the wall,\n\
Eight green bottles hanging on the wall,\n\
And if one green bottle should accidentally fall,\n\
There'll be seven green bottles hanging on the wall.\n\n",
                );
            }
            7 => {
                s.push_str(
                    "Seven green bottles hanging on the wall,\n\
Seven green bottles hanging on the wall,\n\
And if one green bottle should accidentally fall,\n\
There'll be six green bottles hanging on the wall.\n\n",
                );
            }
            6 => {
                s.push_str(
                    "Six green bottles hanging on the wall,\n\
Six green bottles hanging on the wall,\n\
And if one green bottle should accidentally fall,\n\
There'll be five green bottles hanging on the wall.\n\n",
                );
            }
            5 => {
                s.push_str(
                    "Five green bottles hanging on the wall,\n\
Five green bottles hanging on the wall,\n\
And if one green bottle should accidentally fall,\n\
There'll be four green bottles hanging on the wall.\n\n",
                );
            }
            4 => {
                s.push_str(
                    "Four green bottles hanging on the wall,\n\
Four green bottles hanging on the wall,\n\
And if one green bottle should accidentally fall,\n\
There'll be three green bottles hanging on the wall.\n\n",
                );
            }
            3 => {
                s.push_str(
                    "Three green bottles hanging on the wall,\n\
Three green bottles hanging on the wall,\n\
And if one green bottle should accidentally fall,\n\
There'll be two green bottles hanging on the wall.\n\n",
                );
            }
            2 => {
                s.push_str(
                    "Two green bottles hanging on the wall,\n\
Two green bottles hanging on the wall,\n\
And if one green bottle should accidentally fall,\n\
There'll be one green bottle hanging on the wall.\n\n",
                );
            }
            1 => {
                s.push_str(
                    "One green bottle hanging on the wall,\n\
One green bottle hanging on the wall,\n\
And if one green bottle should accidentally fall,\n\
There'll be no green bottles hanging on the wall.\n\n",
                );
            }
            _ => {
                println!("no fount");
            }
        }
        if e == take_down {
            break;
        }
    }

    s
}
