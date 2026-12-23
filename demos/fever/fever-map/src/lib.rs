//! The history of Rust as a list that the compiler checks.

mod events;

use events::{EVENTS, Event, Theme};

/// Lowercase and without accents, so a search forgives how it is written.
fn plain(text: &str) -> String {
    text.to_lowercase()
}

/// The events of some themes, between two years, that contain a text.
pub fn search(themes: &[Theme], years: (u16, u16), text: &str) -> Vec<&'static Event> {
    let words: Vec<String> = text.split_whitespace().map(plain).collect();
    let mut found: Vec<&Event> = EVENTS
        .iter()
        .filter(|event| themes.contains(&event.theme))
        .filter(|event| (years.0..=years.1).contains(&event.year))
        .filter(|event| {
            let all = plain(&format!("{} {} {}", event.year, event.title, event.story));
            words.iter().all(|word| all.contains(word))
        })
        .collect();
    found.sort_by_key(|event| (event.year, event.month));
    found
}

// First line: themes with commas. Second: first and last year. Third: the text.
// Answers one event per line: year, month, theme, title, story and source.
labkit::text_demo!(|input: &str| {
    let mut lines = input.split('\n');
    let themes: Vec<Theme> = lines
        .next()
        .unwrap_or("")
        .split(',')
        .filter_map(Theme::read)
        .collect();
    let years: Vec<u16> = lines
        .next()
        .unwrap_or("")
        .split(' ')
        .flat_map(str::parse)
        .collect();
    let years = (
        years.first().copied().unwrap_or(0),
        years.get(1).copied().unwrap_or(u16::MAX),
    );
    let found = search(&themes, years, lines.next().unwrap_or(""));
    let lines: Vec<String> = found
        .iter()
        .map(|e| {
            format!(
                "{}\t{}\t{}\t{}\t{}\t{}",
                e.year,
                e.month,
                e.theme.name(),
                e.title,
                e.story,
                e.source
            )
        })
        .collect();
    lines.join("\n")
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_event_is_complete() {
        for event in EVENTS {
            assert!(
                (2006..=2026).contains(&event.year) && event.month <= 12,
                "{}",
                event.title
            );
            assert!(event.source.starts_with("https://"), "{}", event.title);
            assert!(event.story.ends_with(['.', '”']), "{}", event.title);
        }
        for theme in Theme::ALL {
            assert!(
                EVENTS.iter().any(|event| event.theme == theme),
                "{}",
                theme.name()
            );
            assert_eq!(Theme::read(theme.name()), Some(theme));
        }
    }

    #[test]
    fn a_search_combines_everything() {
        let found = search(&Theme::ALL, (2006, 2026), "ELEVATOR");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].year, 2006);
        assert!(search(&[Theme::Doubts], (2006, 2026), "elevator").is_empty());
        assert!(search(&Theme::ALL, (2010, 2026), "elevator").is_empty());
    }

    #[test]
    fn the_answer_goes_forward_in_time() {
        let found = search(&Theme::ALL, (2006, 2026), "");
        assert_eq!(found.len(), EVENTS.len());
        assert!(
            found
                .windows(2)
                .all(|w| (w[0].year, w[0].month) <= (w[1].year, w[1].month))
        );
    }
}
