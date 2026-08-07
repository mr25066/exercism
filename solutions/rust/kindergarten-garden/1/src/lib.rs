pub fn plants(diagram: &str, student: &str) -> Vec<&'static str> {
    // Plant	Diagram encoding
    // Grass	G
    // Clover	C
    // Radish	R
    // Violet	V
    let mut posicion = 0;
    let plants: Vec<&str> = diagram.split("\n").collect();
    match student {
        "Alice" => posicion = 0,
        "Bob" => posicion = 1,
        "Charlie" => posicion = 2,
        "David" => posicion = 3,
        "Eve" => posicion = 4,
        "Fred" => posicion = 5,
        "Ginny" => posicion = 6,
        "Harriet" => posicion = 7,
        "Ileana" => posicion = 8,
        "Joseph" => posicion = 9,
        "Kincaid" => posicion = 10,
        "Larry" => posicion = 11,
        _ => panic!("Invalid student"),
    }

    let f1: Vec<char> = plants[0].chars().collect();
    let f2: Vec<char> = plants[1].chars().collect();

    let mut planta = Vec::new();
    planta.push(f1[posicion * 2]);
    planta.push(f1[(posicion * 2) + 1]);
    planta.push(f2[posicion * 2]);
    planta.push(f2[(posicion * 2) + 1]);
    let mut resultado = Vec::<&'static str>::new();
    for plan in planta {
        match plan {
            'G' => resultado.push("grass"),
            'C' => resultado.push("clover"),
            'R' => resultado.push("radishes"),
            'V' => resultado.push("violets"),
            _ => panic!("Invalid student"),
        }
    }
    resultado
}
