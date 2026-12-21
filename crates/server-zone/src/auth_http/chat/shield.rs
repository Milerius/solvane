//! Only comparison copies are normalized. The owner sees the submitted text.

use std::{
    collections::{BTreeSet, VecDeque},
    time::Duration,
};
use tokio::time::Instant;
use unicode_normalization::UnicodeNormalization;

pub(super) const COOLDOWN: Duration = Duration::from_mins(15);
const WINDOW: Duration = Duration::from_mins(1);
const RAPID: Duration = Duration::from_secs(2);

#[derive(Default)]
pub(super) struct Shield {
    samples: VecDeque<(Instant, String)>,
    until: Option<Instant>,
}

fn normalized(text: &str) -> String {
    text.nfkc()
        .flat_map(char::to_lowercase)
        .filter(|&c| {
            !matches!(c,'\u{ad}' | '\u{200b}'..='\u{200f}' |
            '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}')
        })
        .collect::<String>()
        .split_whitespace()
        .map(|w| {
            if w.starts_with("https://") || w.starts_with("http://") || w.starts_with("www.") {
                "<url>"
            } else {
                w
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn trigrams(text: &str) -> BTreeSet<[char; 3]> {
    let chars: Vec<_> = text.chars().collect();
    chars.windows(3).map(|w| [w[0], w[1], w[2]]).collect()
}

fn similar(a: &BTreeSet<[char; 3]>, other: &str) -> bool {
    if other.chars().count() < 20 {
        return false;
    }
    let b = trigrams(other);
    let common = a.intersection(&b).count();
    common * 100 >= 85 * (a.len() + b.len() - common)
}

impl Shield {
    /// Returns (sender-only, newly muted). Repeated sends never extend a mute.
    pub(super) fn observe(&mut self, text: &str, now: Instant) -> (bool, bool) {
        if self.until.is_some_and(|t| t > now) {
            return (true, false);
        }
        let key = normalized(text);
        self.samples
            .retain(|(at, _)| now.duration_since(*at) < WINDOW);
        let rapid = self
            .samples
            .iter()
            .rev()
            .take_while(|(at, _)| now.duration_since(*at) < RAPID)
            .count();
        let duplicates = self.samples.iter().filter(|(_, s)| *s == key).count();
        let fuzzy = key.chars().count() >= 20 && {
            let grams = trigrams(&key);
            self.samples
                .iter()
                .filter(|(_, s)| similar(&grams, s))
                .take(3)
                .count()
                >= 3
        };
        if duplicates >= 2 || rapid >= 5 || fuzzy {
            self.samples.clear();
            self.until = Some(now + COOLDOWN);
            return (true, true);
        }
        if self.samples.len() >= 20 {
            self.samples.pop_front();
        }
        self.samples.push_back((now, key));
        (false, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fingerprints_are_bounded_and_short_phrases_do_not_trigger_fuzzy_matches() {
        let now = Instant::now();
        let mut shield = Shield::default();
        for i in 0..21 {
            let at = now + Duration::from_secs(i);
            assert_eq!(shield.observe(&format!("talk {i}"), at), (false, false));
        }
        assert_eq!(shield.samples.len(), 20);
        assert_eq!(
            shield.samples.front().map(|(_, text)| text.as_str()),
            Some("talk 1")
        );
        let later = now + Duration::from_secs(22);
        assert_eq!(
            shield.observe("Anyone for the belfry tonight?", later),
            (false, false)
        );
        assert_eq!(shield.observe("talk 0", later), (false, false));
        assert_eq!(shield.observe("talk 0", later), (false, false));
    }

    #[test]
    fn exact_repeats_fold_unicode_and_urls_and_cooldown_does_not_slide() {
        let now = Instant::now();
        let mut shield = Shield::default();
        for text in ["ＧＯ  http://example.org", "go www.example.org"] {
            assert_eq!(shield.observe(text, now), (false, false));
        }
        assert_eq!(
            shield.observe("G\u{200b}O https://other.example", now),
            (true, true)
        );
        assert_eq!(
            shield.observe("test", now + COOLDOWN - Duration::from_millis(1)),
            (true, false)
        );
        assert_eq!(shield.observe("test", now + COOLDOWN), (false, false));
    }
    #[test]
    fn rapid_distinct_messages_and_fuzzy_templates_are_bounded_by_time() {
        let now = Instant::now();
        let mut shield = Shield::default();
        for n in 0..5 {
            assert!(!shield.observe(&n.to_string(), now).0);
        }
        assert!(shield.observe("extra", now).0);
        let mut slow = Shield::default();
        for n in 0..4 {
            let msg = format!("large repeating message for the tavern {n}");
            assert_eq!(
                slow.observe(&msg, now + Duration::from_secs(n * 10)).0,
                n == 3
            );
        }
        let mut spaced = Shield::default();
        for n in 0..100 {
            assert!(!spaced.observe("hello", now + WINDOW * n).0);
        }
    }
}
