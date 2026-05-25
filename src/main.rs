use std::sync::{Arc, Mutex};

use cursive::views::{Dialog, EditView, LinearLayout, TextView};
use cursive::traits::*;
use cursive::event::Key;
mod game;
use game::guesser::Guesser;

fn main() {
    let guesser = Guesser::default();
    let mwl = guesser.max_word_len;
    let mgl = guesser.max_guess_len;
    let am_guesser = Arc::new(Mutex::new(guesser));
    let mut siv = cursive::default();

    siv.add_global_callback(Key::Esc, |s| s.quit());
    //let words = guesser.max_word

    let entry = EditView::new()
                .max_content_width(mwl)
                .on_edit(|s, text, _cursor| {

                    s.call_on_name("entry", |view: &mut EditView| {
                        let filtered = text.chars().filter(|c| c.is_alphabetic()).collect::<String>();
                        view.set_content(filtered.to_lowercase());
                    }).unwrap();
                })
                .on_submit(  {
                    let guesser =  Arc::clone(&am_guesser);
                    
                    move |s, text| {
                        let mut guesser = guesser.lock().unwrap();
                        s.call_on_name(&guesser.g_count.to_string(), |view: &mut TextView| {
                            if text.len() < guesser.max_word_len  { return; }

                            view.set_content(guesser.build_styled_string(text));
                            if guesser.g_count < guesser.max_guess_len - 1 { guesser.g_count +=1; }
                        }).unwrap();

                        s.call_on_name("entry", |view: &mut EditView| {
                            view.set_content("");
                        }).unwrap();
                    }
                })
                .with_name("entry")
                .fixed_width(mwl+3);
    
    let layout  = (0..mgl).fold(LinearLayout::vertical(), |ll, i|
        ll.child(TextView::new(" ").with_name(i.to_string()))
    );
    siv.add_layer(Dialog::around(layout
        .child(TextView::new((0..mwl+3).map(|_| "~").collect::<String>()))
        .child(entry)).title("WORDLE"));

    siv.run();
}
