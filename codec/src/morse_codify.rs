use crate::morse::list::table_morse;
use std::collections::HashMap;

pub struct MorseCodify {
    table: HashMap<char, &'static str>,
}

impl MorseCodify {
    pub fn new() -> Self {
        Self {
            table: table_morse(),
        }
    }

    pub fn encode(&self, text: &str) -> String {
        let upper_text = text.to_uppercase();
        let mut encoded = String::new(); 

        for character in upper_text.chars() { 
            match self.table.get(&character) {
                Some(morse_code) => {
                    encoded.push_str(morse_code);
                    encoded.push_str(" ");
                }
                None => {}
            }
        }

        encoded.trim().to_string()
    }

    pub fn decode(&self, morse: &str) -> String {
        let mut decoded = String::new();

        for morse_symbol in morse.split_whitespace() {
            for (character, morse_code) in &self.table {
                if *morse_code == morse_symbol {
                    decoded.push(*character);
                }
            }
        }

        decoded
    }
}