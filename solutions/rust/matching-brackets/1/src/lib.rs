pub fn brackets_are_balanced(string: &str) -> bool {
    let mut v = Vec::new();
    for i in string.chars() {
        if i=='{'||i=='['||i=='(' {
            v.push(i);
        }
        match i {
    ')' => {
        if v.pop() != Some('(') {
            return false;
        }
    }
    ']' => {
        if v.pop() != Some('[') {
            return false;
        }
    }
    '}' => {
        if v.pop() != Some('{') {
            return false;
        }
    }
 _ => {}
        }
    }

    v.is_empty()
}
