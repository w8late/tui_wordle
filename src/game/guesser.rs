use rand::prelude::*;
use std::{fs::File, io::{self, BufRead}};

use cursive::{theme::{BaseColor, ColorStyle, Style}, utils::markup::StyledString};

pub struct Guesser {
    word_to_guess: String,
    pub max_word_len: usize,
    pub max_guess_len: usize,
    pub g_count: usize,  
}

impl Guesser {
    pub fn new(word_to_guess: String) -> Self {
        Self {
            word_to_guess,
            g_count: 0,
            max_word_len: 0,
            max_guess_len: 0,
        }
    }

    pub fn build_styled_string(&self, guess: &str) -> StyledString {
        use BaseColor::*;
       
        let mut wtg = self.word_to_guess.clone(); //copy of word to guess
        let mut to_remove =  Vec::new(); // indices to remove from wtg 

        //first pass: remove any letters from wtg that are correct
        for (i, c) in guess.char_indices() {
            if wtg.chars().nth(i).unwrap() == c {
                to_remove.push(i);
            }
        }
        for i in to_remove.iter().rev() {
            wtg.remove(*i);
        }

        //second pass: actually style guess
        let mut styled = StyledString::new();
        for (i, c) in guess.char_indices() {
            let mut s = Style::highlight();
            s.color = ColorStyle::front(Black); //by default, assume the letter isn't even in the word
            
            //if it is in the word, highlight the letter as yellow and remove it from wtg
            if wtg.contains(c) {
                s.color = ColorStyle::front(Yellow);
                wtg.remove(wtg.find(c).unwrap());
            }
            
            //if it is correct highlight the letter as green
            if self.word_to_guess.chars().nth(i).unwrap() == c {
                s.color = ColorStyle::front(Green);
                //TODO! if all letters are correct, then end the game
            }
            styled.append_styled(c.to_string(), s);
        }
        styled
    }

    pub fn max_word_length(mut self, len: usize ) -> Self {
        self.max_word_len = len;
        self
    }

    pub fn max_guesses(mut self, len: usize) -> Self {
        self.max_guess_len = len;
        self
    }
}

impl Default for Guesser {
    fn default() -> Self {
        //TODO! use a random word as the default 
        Guesser::new(get_random_word("assets/words.txt"))
            .max_word_length(5)
            .max_guesses(6)
    }
}

fn get_random_word(filename: &str) -> String  {
    let count: usize;
    {
        let file = File::open(filename).expect(&format!("Could not open file {}", filename));
        let lines = std::io::Result::Ok(io::BufReader::new(file).lines()).expect("Could not read lines");
        count = lines.count();
    }
    let file = File::open(filename).expect(&format!("Could not open file {}", filename));
    let mut lines = std::io::Result::Ok(io::BufReader::new(file).lines()).expect("Could not read lines");
    let mut rng = rand::rng();
    lines.nth(rng.random_range(0..count)).unwrap().expect("idk")
}
