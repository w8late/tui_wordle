use cursive::{theme::{BaseColor, ColorStyle, Style}, utils::markup::StyledString};

pub struct Guesser<'a> {
    pub word_to_guess: &'a str,
    pub max_word_len: usize,
    pub max_guess_len: usize,
    pub g_count: usize, 
    pub solved: bool, 
}

impl<'a> Guesser<'a> {
    pub fn new(word_to_guess: &'a str) -> Self {
        Self {
            word_to_guess,
            g_count: 0,
            max_word_len: 0,
            max_guess_len: 0,
            solved: false,
        }
    }

    pub fn build_styled_string(&mut self, guess: &str) -> StyledString {
        use BaseColor::*;
       
        let mut wtg = String::from(self.word_to_guess); //copy of word to guess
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
        let mut correct_chars = 0;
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
                correct_chars += 1;
            }
            styled.append_styled(c.to_string(), s);
        }
        if correct_chars == self.word_to_guess.len() {
            self.solved = true;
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

impl<'a> Default for Guesser<'a> {
    fn default() -> Self {
        //TODO! use a random word as the default 
        Guesser::new("apple")
            .max_word_length(5)
            .max_guesses(6)
    }
}
