use dashmap::{DashMap, iter::Iter, mapref::{multiple::RefMulti, one::Ref}};
use std::{
    hash::RandomState,
    sync::atomic::{AtomicUsize, Ordering},
};
use strsim::jaro_winkler;

use super::{Signal, SignalId};

const SIMILARITY_THRESHOLD: f64 = 0.7;

#[derive(Debug)]
pub struct Vocabulary {
    storage: DashMap<SignalId, Signal>,
    next_id: AtomicUsize,
}

impl Vocabulary {
    pub fn new() -> Self {
        Vocabulary {
            storage: DashMap::new(),
            next_id: AtomicUsize::new(0),
        }
    }

    fn add(&self, signal: Signal) -> SignalId {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        self.storage.insert(id, signal);
        id
    }

    fn find_similar<'a>(&'a self, name: &str) -> Vec<(RefMulti<'a, SignalId, Signal>, i32)> {
        let mut results = self.signals()
            .filter_map(|signal| name_match(signal, name))
            .collect::<Vec<_>>();
        results.sort_by(|a, b| a.1.cmp(&b.1).reverse());
        results
    }

    fn find_exact<'a>(&'a self, name: &str) -> Option<RefMulti<'a, SignalId, Signal>> {
        self.signals().find(|signal| signal.value().name == name)
    }

    fn get<'a>(&'a self, id: SignalId) -> Option<Ref<'a, SignalId, Signal>> {
        self.storage.get(&id)
    }

    fn signals<'a>(
        &'a self,
    ) -> Iter<'a, SignalId, Signal, RandomState, DashMap<SignalId, Signal, RandomState>> {
        self.storage.iter()
    }
}

fn name_match<'a>(signal: RefMulti<'a, SignalId, Signal>, query: &str) -> Option<(RefMulti<'a, SignalId, Signal>, i32)> {
    let value = signal.value().name.as_str();
    let similarity = jaro_winkler(value, query);
    if similarity > SIMILARITY_THRESHOLD {
        let similarity = (similarity * 1000.0).round() as i32;
        Some((signal, similarity))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_single() {
        // Arrange
        let vocabulary = Vocabulary::new();
        let signal = Signal::new("test_signal").with_description("Some very detailed description.");

        // Act
        let id = vocabulary.add(signal);

        // Assert
        let result = vocabulary
            .get(id)
            .expect("There should be a signal for this ID.");
        assert_eq!(result.value().name, "test_signal");
        assert_eq!(
            result
                .value()
                .description
                .as_ref()
                .expect("The signal was added with description. There should be a description retrieved from the vocabulary."),
            "Some very detailed description.",
        );
    }

    #[test]
    fn test_find_similar_many_matches() {
        // Arrange
        let vocabulary = Vocabulary::new();
        vocabulary.add(Signal::new("test_signal_1"));
        vocabulary.add(Signal::new("test-signal-2"));
        vocabulary.add(Signal::new("very_different_name"));

        // Act
        let result = vocabulary.find_similar("test_signal");

        // Assert
        assert_eq!(result.len(), 2, "There should be two signals with similar names.");
        assert_eq!(
            result[0].0.value().name, "test_signal_1",
            "The first signal should be the one with the most similar name."
        );
        assert!(
            result[0].1 > 950,
            "The first signal is close to the exact match and should have a similarity score greater than 0.95, but it was {}.",
            result[0].1
        );
        assert_eq!(
            result[1].0.value().name, "test-signal-2",
            "The second signal should be the one with the second most similar name."
        );
        assert!(
            result[1].1 > 800,
            "The second signal is still close and should have a similarity score greater than 0.80, but it was {}.",
            result[1].1
        );
    }

    #[test]
    fn test_find_exact() {
        // Arrange
        let vocabulary = Vocabulary::new();
        vocabulary.add(Signal::new("test_signal_1"));
        vocabulary.add(Signal::new("test-signal-2"));
        vocabulary.add(Signal::new("very_different_name"));

        // Act
        let result = vocabulary.find_exact("test_signal_1");

        // Assert
        assert!(result.is_some(), "There should be a signal with the exact name.");
        assert_eq!(
            result.unwrap().value().name,
            "test_signal_1",
            "The signal should have the exact name."
        );
    }
}
