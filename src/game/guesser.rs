pub struct Guesser<'a> {
    #[allow(dead_code)]
    word_to_guess: &'a str,
    pub guesses: Vec<String>,
    pub max_word_len: usize,
    pub max_guess_len: usize,
}

impl<'a> Guesser<'a> {
    pub fn new(word_to_guess: &'a str) -> Self {
        Self {
            word_to_guess,
            guesses: Vec::new(),
            max_word_len: 0,
            max_guess_len: 0,
        }
    }

    pub fn compare_guess(self, guess: &str) -> &str {

    }

    pub fn max_word_length(mut self, len: usize ) -> Self {
        self.max_word_len = len;
        self
    }

    pub fn max_guesses(mut self, len: usize) -> Self {
        self.max_guess_len = len;
        self.guesses = Vec::with_capacity(len);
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
