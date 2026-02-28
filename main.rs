use std::collections::HashMap;

fn main() {
    let mut numeros = vec![10, 20, 30];
    numeros.push(40);
    println!("Vector de números: {:?}", numeros);

    let mut notas = HashMap::new();
    notas.insert("Pamela", 95);
    notas.insert("Luis", 88);
    notas.insert("Ana", 100);
    
    println!("Notas de estudiantes:");
    for (nombre, nota) in &notas {
        println!("{} -> {}", nombre, nota);
    }

    let persona = ("Raquel", 20, 1.60);
    println!("Tupla persona: {:?}", persona);
}
