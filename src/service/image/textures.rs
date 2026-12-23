//! Retire remote artwork across all three egui caches (bytes, decoded images and GPU).
//! A texture hit bypasses the bytes loader, so track actual use here. Time is shared
//! across windows, unlike egui's per-viewport frame counters.
use std::collections::HashMap;
use std::time::{Duration, Instant};

const SWEEP: Duration = Duration::from_secs(5);
const IDLE: Duration = Duration::from_secs(60);

#[derive(Default)]
pub(super) struct Usage {
    pub(super) seen: HashMap<String, Instant>,
    swept: Option<Instant>,
}

impl Usage {
    pub(super) fn touch(&mut self, uri: &str, now: Instant) {
        if let Some(last) = self.seen.get_mut(uri) {
            *last = now;
        } else {
            self.seen.insert(uri.to_owned(), now);
        }
    }

    pub(super) fn expired(&mut self, now: Instant) -> Vec<String> {
        if self
            .swept
            .is_some_and(|then| now.duration_since(then) < SWEEP)
        {
            return Vec::new();
        }
        self.swept = Some(now);
        self.seen
            .extract_if(|_, last| now.duration_since(*last) >= IDLE)
            .map(|(uri, _)| uri)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_visible_logo_survives_scrolling_through_thousands_of_others() {
        let mut usage = Usage::default();
        let start = Instant::now();
        for i in 0..10_000 {
            usage.touch(&i.to_string(), start);
        }
        usage.touch("42", start + IDLE);
        assert_eq!(usage.expired(start + IDLE).len(), 9_999);
        assert!(usage.seen.contains_key("42"));
        assert_eq!(usage.expired(start + IDLE * 2), ["42"]);
    }
}
