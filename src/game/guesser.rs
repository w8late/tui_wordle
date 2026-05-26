use cursive::{theme::{BaseColor, ColorStyle, Style}, utils::markup::StyledString};

pub struct Guesser<'a> {
    #[allow(dead_code)]
    word_to_guess: &'a str,
    pub max_word_len: usize,
    pub max_guess_len: usize,
    pub g_count: usize,
    
}

impl<'a> Guesser<'a> {
    pub fn new(word_to_guess: &'a str) -> Self {
        Self {
            word_to_guess,
            g_count: 0,
            max_word_len: 0,
            max_guess_len: 0,
        }
    }

    pub fn build_styled_string(&self, guess: &str) -> StyledString {
        use BaseColor::*;
       
        let mut wtg = String::from(self.word_to_guess);
        let mut to_remove =  Vec::new();
        for (i, c) in guess.char_indices() {
            if wtg.chars().nth(i).unwrap() == c {
                to_remove.push(i);
            }
        }

        for i in to_remove.iter().rev() {
            wtg.remove(*i);
        }

        let mut styled = StyledString::new();
        for (i, c) in guess.char_indices() {
            let mut s = Style::highlight();
            s.color = ColorStyle::front(Black);
            
            if wtg.contains(c) {
                s.color = ColorStyle::front(Yellow);
                wtg.remove(wtg.find(c).unwrap());
            }

            if self.word_to_guess.chars().nth(i).unwrap() == c {
                s.color = ColorStyle::front(Green);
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

impl<'a> Default for Guesser<'a> {
    fn default() -> Self {
        //TODO! use a random word as the default 
        Guesser::new("apple")
            .max_word_length(5)
            .max_guesses(6)
    }
}
