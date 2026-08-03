pub fn reply(message: &str) -> &str {
    let tiene_letras = message.chars()
    .any(|c| c.is_alphabetic());

    let todas_mayus = message.chars()
    .filter(|c| c.is_alphabetic())
    .all(|c| c.is_uppercase());

    
    if message.trim().is_empty(){
        return "Fine. Be that way!";
    }
    else if todas_mayus && tiene_letras{
        if message.ends_with("?") {
            return "Calm down, I know what I'm doing!";
        }
        return "Whoa, chill out!";
    }
     else if message.trim().ends_with("?"){
        return "Sure.";
    }
    else {
        "Whatever."
    }
   
}
