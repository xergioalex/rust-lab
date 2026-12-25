//! Searches ten thousand invented package names while you type.

use nucleo_matcher::pattern::{CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Matcher, Utf32Str};
use serde::Serialize;

const FIRST: &str = "amber ancient angry arctic autumn azure bitter bold brave bright bronze calm \
    cheerful clever cloudy cold copper coral cosmic crimson crystal curious daring dark dawn deep \
    desert distant dizzy dusty eager early eastern electric elegant emerald endless fancy fast \
    fearless fierce foggy forgotten frozen gentle giant golden grand green happy hidden hollow \
    honest humble icy iron ivory jolly kind lazy light little lively lonely loud lucky magic mellow \
    midnight mighty misty modern mossy noble northern odd old patient plain polite proud purple quick \
    quiet rapid restless royal rusty sandy scarlet secret shiny silent silver sleepy smooth snowy \
    solar spicy steady";
const SECOND: &str = "anchor antenna apple arrow badger bakery balloon banjo basket beacon bear \
    beetle bicycle bridge broom bucket butterfly cactus camera candle canoe castle cello cherry \
    clock cloud comet compass condor crab cricket crow dolphin door dragon drum eagle engine falcon \
    feather fern ferry fiddle forest fossil fox garden ghost glacier guitar hammer harbor hawk \
    hedgehog heron island jaguar kettle kite ladder lantern lemon lighthouse lizard lobster magnet \
    maple marble meadow meteor mirror monkey mountain needle nest notebook ocean octopus orchid otter \
    owl paper parrot pebble penguin piano pirate planet pocket pumpkin rabbit radio raven river robot \
    rocket sailor teapot tiger violin";

#[derive(Serialize)]
struct Hit {
    name: String,
    score: u32,
    /// Positions of the letters that matched.
    letters: Vec<u32>,
}

#[derive(Serialize)]
struct Answer {
    searched: usize,
    matching: usize,
    best: Vec<Hit>,
}

fn names() -> impl Iterator<Item = String> {
    FIRST
        .split(' ')
        .flat_map(|a| SECOND.split(' ').map(move |b| format!("{a}-{b}")))
}

pub fn find(query: &str) -> String {
    let mut matcher = Matcher::new(Config::DEFAULT);
    let pattern = Pattern::parse(query, CaseMatching::Ignore, Normalization::Smart);
    let mut buffer = Vec::new();
    let mut searched = 0;

    let mut found: Vec<(u32, String)> = names()
        .inspect(|_| searched += 1)
        .filter_map(|name| {
            let score = pattern.score(Utf32Str::new(&name, &mut buffer), &mut matcher)?;
            Some((score, name))
        })
        .collect();
    found.sort_by(|(a, x), (b, y)| b.cmp(a).then(x.len().cmp(&y.len())).then(x.cmp(y)));

    let matching = found.len();
    let best = found
        .into_iter()
        .take(10)
        .map(|(score, name)| {
            let mut letters = Vec::new();
            pattern.indices(
                Utf32Str::new(&name, &mut buffer),
                &mut matcher,
                &mut letters,
            );
            letters.sort_unstable();
            letters.dedup();
            Hit {
                name,
                score,
                letters,
            }
        })
        .collect();
    serde_json::to_string(&Answer {
        searched,
        matching,
        best,
    })
    .expect("valid JSON")
}

labkit::text_demo!(find);

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn there_are_ten_thousand_different_names() {
        assert_eq!(names().collect::<HashSet<_>>().len(), 10_000);
    }

    #[test]
    fn the_start_of_a_word_is_worth_more() {
        assert!(find("goldrag").contains(r#""best":[{"name":"golden-dragon""#));
    }
}
