//! The list of tracks waiting to be played, and the order they are played in.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct QueueItem {
    /// Absent for a file opened directly rather than from the library.
    pub track_id: Option<i64>,
    pub path: String,
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub duration_ms: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueEntry {
    /// Identifies this place in the queue; the same file may appear twice.
    pub id: u64,
    #[serde(flatten)]
    pub item: QueueItem,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RepeatMode {
    #[default]
    Off,
    All,
    One,
}

#[derive(Debug, Default)]
pub struct Queue {
    /// In the order shown to the user.
    entries: Vec<QueueEntry>,
    /// Entry ids in the order they are played.
    order: Vec<u64>,
    current: Option<u64>,
    shuffle: bool,
    repeat: RepeatMode,
    last_id: u64,
    version: u64,
}

impl Queue {
    pub fn entries(&self) -> &[QueueEntry] {
        &self.entries
    }

    pub fn current(&self) -> Option<&QueueEntry> {
        let id = self.current?;
        self.entries.iter().find(|e| e.id == id)
    }

    /// Position of the current entry in the displayed list.
    pub fn current_index(&self) -> Option<usize> {
        let id = self.current?;
        self.entries.iter().position(|e| e.id == id)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Changes whenever the list or the current entry does.
    pub fn version(&self) -> u64 {
        self.version
    }

    pub fn shuffle(&self) -> bool {
        self.shuffle
    }

    pub fn repeat(&self) -> RepeatMode {
        self.repeat
    }

    pub fn set_repeat(&mut self, repeat: RepeatMode) {
        self.repeat = repeat;
    }

    pub fn set_shuffle(&mut self, shuffle: bool) {
        self.shuffle = shuffle;
        self.reorder();
    }

    /// Replaces the queue and selects the entry at `start`.
    pub fn replace(&mut self, items: Vec<QueueItem>, start: usize) {
        self.entries = self.number(items);
        self.current = self
            .entries
            .get(start.min(self.entries.len().saturating_sub(1)))
            .map(|e| e.id);
        self.reorder();
        self.version += 1;
    }

    pub fn append(&mut self, items: Vec<QueueItem>) {
        let added = self.number(items);
        for entry in &added {
            // When shuffling, mix newcomers into what is still to come.
            let at = if self.shuffle {
                let first = self.order_position().map_or(0, |p| p + 1);
                fastrand::usize(first..=self.order.len())
            } else {
                self.order.len()
            };
            self.order.insert(at, entry.id);
        }
        self.entries.extend(added);
        self.version += 1;
    }

    /// Inserts directly after the current entry.
    pub fn play_next(&mut self, items: Vec<QueueItem>) {
        let added = self.number(items);
        let list_at = self.current_index().map_or(0, |i| i + 1);
        let order_at = self.order_position().map_or(0, |p| p + 1);
        for (offset, entry) in added.into_iter().enumerate() {
            self.order.insert(order_at + offset, entry.id);
            self.entries.insert(list_at + offset, entry);
        }
        self.version += 1;
    }

    /// Returns whether the removed entry was the current one.
    pub fn remove(&mut self, id: u64) -> bool {
        let was_current = self.current == Some(id);
        if was_current {
            let at = self.order_position();
            self.current = at.and_then(|p| self.order.get(p + 1).copied());
        }
        self.entries.retain(|e| e.id != id);
        self.order.retain(|&o| o != id);
        self.version += 1;
        was_current
    }

    /// Moves a row of the displayed list.
    pub fn move_entry(&mut self, from: usize, to: usize) {
        if from >= self.entries.len() || to >= self.entries.len() {
            return;
        }
        let entry = self.entries.remove(from);
        self.entries.insert(to, entry);
        if !self.shuffle {
            self.order = self.entries.iter().map(|e| e.id).collect();
        }
        self.version += 1;
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.order.clear();
        self.current = None;
        self.version += 1;
    }

    pub fn jump(&mut self, id: u64) -> bool {
        let found = self.entries.iter().any(|e| e.id == id);
        if found {
            self.current = Some(id);
            self.version += 1;
        }
        found
    }

    /// Moves to the following entry. `automatic` means the track ran out, so
    /// "repeat one" applies. Returns `false` at the end of the queue.
    pub fn advance(&mut self, automatic: bool) -> bool {
        if automatic && self.repeat == RepeatMode::One && self.current.is_some() {
            return true;
        }
        let next = match self.order_position() {
            Some(p) => self.order.get(p + 1).copied(),
            None => self.order.first().copied(),
        };
        let next = next.or_else(|| {
            (self.repeat != RepeatMode::Off)
                .then(|| self.order.first().copied())
                .flatten()
        });
        next.is_some_and(|id| self.jump(id))
    }

    /// Moves to the preceding entry, staying on the first unless repeating.
    pub fn back(&mut self) -> bool {
        let previous = match self.order_position() {
            Some(0) if self.repeat != RepeatMode::Off => self.order.last().copied(),
            Some(p) => self.order.get(p.saturating_sub(1)).copied(),
            None => self.order.first().copied(),
        };
        previous.is_some_and(|id| self.jump(id))
    }

    fn order_position(&self) -> Option<usize> {
        let id = self.current?;
        self.order.iter().position(|&o| o == id)
    }

    fn number(&mut self, items: Vec<QueueItem>) -> Vec<QueueEntry> {
        items
            .into_iter()
            .map(|item| {
                self.last_id += 1;
                QueueEntry {
                    id: self.last_id,
                    item,
                }
            })
            .collect()
    }

    /// Rebuilds the play order. Shuffled, the current entry comes first so that
    /// every other one is still ahead.
    fn reorder(&mut self) {
        self.order = self.entries.iter().map(|e| e.id).collect();
        if self.shuffle {
            fastrand::shuffle(&mut self.order);
            if let Some(p) = self.order_position() {
                self.order.swap(0, p);
            }
        }
    }
}
