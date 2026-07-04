use std::collections::HashMap;



fn main() {

    let mut words=HashMap::new();
    
    let file = std::env::args().nth(1).expect("Please provide a file name");
    let text = std::fs::read_to_string(file).expect("Failed to load file");
    for word in text.split_whitespace(){
        if word.len() < 3 || !word.chars().all(char::is_alphabetic) {
            continue;
        }
        *words.entry(word).or_insert(0) +=1;
    }

    let mut word_count: Vec<(&str,u32)> = words.into_iter().collect();
    word_count.sort_by(|a,b| b.1.cmp(&a.1));

    for tup in &word_count[0..100]{
        println!("'{}' appeared: {} times",tup.0,tup.1);
    }

}