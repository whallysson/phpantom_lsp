//! Telling a parse of a file on disk that the file changed while it ran.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

/// The files that changed on disk while something was reading one.
///
/// Whoever handles a change withdraws what the file declared and has it
/// read again.  A parse that read the old text can publish it after that,
/// and nothing would replace it until the file's next change.  So a parse
/// [begins](Self::begin) a read before it opens the file, and once it has
/// published asks whether the file is [outdated](DiskRead::outdated).  A
/// change noted after that question withdraws what was published.
///
/// Changes are only kept while a read is under way, so this stays empty
/// apart from the odd overlap.
#[derive(Default)]
pub(crate) struct DiskReads {
    /// Counts the changes noted.  Only advanced under `state`'s lock.
    clock: AtomicU64,
    state: parking_lot::Mutex<State>,
}

#[derive(Default)]
struct State {
    /// How many reads are under way.
    reading: usize,
    /// URI → the clock at its last change.
    changed: HashMap<String, u64>,
}

impl DiskReads {
    /// Start a read.  Call it before opening the file.
    pub(crate) fn begin(&self) -> DiskRead<'_> {
        let mut state = self.state.lock();
        state.reading += 1;
        DiskRead {
            reads: self,
            began: self.clock.load(Ordering::Acquire),
        }
    }

    /// Record that `uris` changed on disk.  Call it before withdrawing what
    /// they declared.
    pub(crate) fn note_changed<'u>(&self, uris: impl IntoIterator<Item = &'u str>) {
        let mut state = self.state.lock();
        if state.reading == 0 {
            return;
        }
        let now = self.clock.load(Ordering::Acquire) + 1;
        state
            .changed
            .extend(uris.into_iter().map(|uri| (uri.to_owned(), now)));
        self.clock.store(now, Ordering::Release);
    }
}

/// A read of one or more files, under way until dropped.
pub(crate) struct DiskRead<'a> {
    reads: &'a DiskReads,
    began: u64,
}

impl DiskRead<'_> {
    /// Whether the file at `uri` changed since this read began.
    pub(crate) fn outdated(&self, uri: &str) -> bool {
        self.reads.clock.load(Ordering::Acquire) != self.began
            && self
                .reads
                .state
                .lock()
                .changed
                .get(uri)
                .is_some_and(|&changed| changed > self.began)
    }
}

impl Drop for DiskRead<'_> {
    fn drop(&mut self) {
        let mut state = self.reads.state.lock();
        state.reading -= 1;
        if state.reading == 0 {
            state.changed = HashMap::new();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DiskReads;

    #[test]
    fn a_read_is_outdated_by_a_change_of_its_file_since_it_began() {
        let reads = DiskReads::default();
        reads.note_changed(["file:///a.php"]);
        let first = reads.begin();
        assert!(!first.outdated("file:///a.php"));

        reads.note_changed(["file:///a.php"]);
        let second = reads.begin();
        assert!(first.outdated("file:///a.php"));
        assert!(!first.outdated("file:///b.php"));
        assert!(!second.outdated("file:///a.php"));

        drop(first);
        reads.note_changed(["file:///b.php"]);
        assert!(second.outdated("file:///b.php"));
        drop(second);
        assert!(reads.state.lock().changed.is_empty());
    }
}
