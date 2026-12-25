//! Each lamp turns itself off when its owner goes away.

use std::cell::RefCell;

type Diary = RefCell<Vec<String>>;

struct Lamp<'a> {
    room: &'static str,
    diary: &'a Diary,
}

impl<'a> Lamp<'a> {
    fn on(room: &'static str, diary: &'a Diary) -> Self {
        diary.borrow_mut().push(format!("on {room}"));
        Self { room, diary }
    }
}

impl Drop for Lamp<'_> {
    fn drop(&mut self) {
        self.diary.borrow_mut().push(format!("off {}", self.room));
    }
}

fn evening(diary: &Diary) {
    let _kitchen = Lamp::on("kitchen", diary);
    let _hall = Lamp::on("hall", diary);
    let _bedroom = Lamp::on("bedroom", diary);
} // Here, in reverse: bedroom, hall, kitchen.

fn evening_with_early_drop(diary: &Diary) {
    let kitchen = Lamp::on("kitchen", diary);
    let _hall = Lamp::on("hall", diary);
    drop(kitchen);
    let _bedroom = Lamp::on("bedroom", diary);
}

fn evening_with_inner_block(diary: &Diary) {
    let _kitchen = Lamp::on("kitchen", diary);
    {
        let _hall = Lamp::on("hall", diary);
    } // The hall ends with its block.
    let _bedroom = Lamp::on("bedroom", diary);
}

fn evening_with_early_return(diary: &Diary) {
    let _kitchen = Lamp::on("kitchen", diary);
    let tired = true;
    if tired {
        return; // Even here, nobody has to remember the kitchen.
    }
    let _hall = Lamp::on("hall", diary);
}

pub fn tell(story: &str) -> String {
    let diary = Diary::default();
    match story {
        "early" => evening_with_early_drop(&diary),
        "block" => evening_with_inner_block(&diary),
        "return" => evening_with_early_return(&diary),
        _ => evening(&diary),
    }
    diary.into_inner().join("\n")
}

labkit::text_demo!(tell);

#[cfg(test)]
mod tests {
    use super::*;

    fn off(story: &str) -> Vec<String> {
        let told = tell(story);
        told.lines()
            .filter_map(|l| l.strip_prefix("off "))
            .map(String::from)
            .collect()
    }

    #[test]
    fn the_last_one_in_is_the_first_one_out() {
        assert_eq!(off("plain"), ["bedroom", "hall", "kitchen"]);
    }

    #[test]
    fn every_lamp_ends_off_in_every_story() {
        for story in ["plain", "early", "block", "return"] {
            assert_eq!(tell(story).matches("on ").count(), off(story).len());
        }
        assert_eq!(off("early"), ["kitchen", "bedroom", "hall"]);
        assert_eq!(off("block"), ["hall", "bedroom", "kitchen"]);
        assert_eq!(off("return"), ["kitchen"]);
    }
}
