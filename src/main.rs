use std::sync::{Arc, Mutex};

use cursive::views::{Dialog, EditView, LinearLayout, TextView};
use cursive::traits::*;
use cursive::event::Key;
mod game;
use game::Guesser;

fn main() {
    //let guesser = Guesser::default();
    let guesser = Guesser::new("pzazz").max_guesses(6).max_word_length(5);
    let mwl = guesser.max_word_len;
    let mgl = guesser.max_guess_len;
    let am_guesser = Arc::new(Mutex::new(guesser)); //thread safety ig
    let mut siv = cursive::default();

    //quit on escape
    siv.add_global_callback(Key::Esc, |s| s.quit());

    //player input
    let entry = EditView::new()
                .max_content_width(mwl)
                .on_edit(|s, text, _cursor| {
                    s.call_on_name("entry", |view: &mut EditView| {
                        //only characters allowed are the alphabet
                        let filtered = text.chars().filter(|c| c.is_alphabetic()).collect::<String>();
                        view.set_content(filtered.to_lowercase());
                    }).unwrap();
                })
                 .on_submit({
                    let guesser =  Arc::clone(&am_guesser);
                    move |s, text| {
                        let mut guesser = guesser.lock().unwrap();

                        //push player's guess to the screen
                        s.call_on_name(&guesser.g_count.to_string(), |view: &mut TextView| {
                            //dont bother if the guess is less than the word-to-guess
                            if text.len() < guesser.max_word_len  { return; }

                            view.set_content(guesser.build_styled_string(text));
                            
                        }).unwrap();

                        //if the game isnt solved by the last guess, you lost
                        if guesser.g_count < guesser.max_guess_len - 1 { guesser.g_count +=1; }
                        else {
                            s.add_layer(Dialog::text(format!("You Lost! The word was {}", guesser.word_to_guess))
                                .title("GAME OVER")
                                .button("Quit", |s| s.quit()));
                        }
                        //if the game is solved, you won
                        if guesser.solved {
                            //the layer under this will say you lost on the last guess
                            if guesser.g_count == guesser.max_word_len { s.pop_layer(); }
                            s.add_layer(Dialog::text("You Won!")
                                .title("WINNER!")
                                .button("Quit", |s| s.quit()));
                        }
                        
                        //finally clear the input
                        s.call_on_name("entry", |view: &mut EditView| {
                            view.set_content("");
                        }).unwrap();
                    }
                })
                .with_name("entry")
                .fixed_width(mwl+1);
    
    //setup layout and what the player will see
    let layout  = (0..mgl).fold(LinearLayout::vertical(), |ll, i|
        ll.child(TextView::new(" ").with_name(i.to_string()))
    );
    siv.add_layer(Dialog::around(layout
        .child(TextView::new((0..mwl+1).map(|_| "~").collect::<String>()))
        .child(entry)).title("WORDLE").padding_left(2));

    siv.run();
}
