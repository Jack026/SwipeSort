use std::collections::HashMap;

pub const LIMIT: usize = 100;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Screen {
    #[default]
    Deck,
    Review,
    Bin,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Keep,
    Queue,
}
#[derive(Clone, Debug, Default)]
pub struct Item {
    pub uri: String,
    pub name: String,
    pub video: bool,
    pub size: i64,
    pub added: i64,
    pub generation: i64,
    pub modified: i64,
    pub duration: i64,
    pub expires: i64,
    pub trash: bool,
    pub key: String,
}
impl Item {
    pub fn identify(&mut self) {
        self.key = format!(
            "{}|{}|{}|{}|{}",
            self.uri, self.generation, self.added, self.modified, self.size
        );
    }
    pub fn matches(&self, filter: u8) -> bool {
        filter == 0 || filter == if self.video { 2 } else { 1 }
    }
}
pub fn swipe(x: f32, y: f32, width: f32) -> Option<Choice> {
    if width > 0.0 && x.abs() >= 0.26 * width && x.abs() > 1.35 * y.abs() {
        Some(if x > 0.0 { Choice::Keep } else { Choice::Queue })
    } else {
        None
    }
}
pub fn size(n: i64) -> String {
    if n >= 1_000_000_000 {
        format!("{:.1} GB", n as f64 / 1e9)
    } else if n >= 1_000_000 {
        format!("{:.1} MB", n as f64 / 1e6)
    } else {
        format!("{} KB", (n + 999) / 1000)
    }
}
#[derive(Default)]
pub struct Deck {
    pub items: Vec<Item>,
    pub screen: Screen,
    pub filter: u8,
    pub pos: usize,
    pub choices: HashMap<String, Choice>,
    pub history: Vec<String>,
    pub indices: Vec<usize>,
    pub pending: Vec<usize>,
    pub total: usize,
}
impl Deck {
    pub fn current(&self) -> Option<&Item> {
        self.indices.get(self.pos).map(|&i| &self.items[i])
    }
    pub fn rebuild(&mut self) {
        self.indices.clear();
        self.pending.clear();
        self.total = 0;
        for (i, f) in self.items.iter().enumerate() {
            if f.trash {
                if self.screen == Screen::Bin {
                    self.indices.push(i);
                }
                continue;
            }
            let choice = self.choices.get(&f.key);
            if choice == Some(&Choice::Queue) {
                self.pending.push(i);
                if self.screen == Screen::Review {
                    self.indices.push(i)
                }
            }
            if self.screen == Screen::Deck && f.matches(self.filter) {
                self.total += 1;
                if choice.is_none() {
                    self.indices.push(i)
                }
            }
        }
        // The normal deck is rebuilt from *undecided* files, so the previous
        // offset would skip items when returning from a system dialog.
        self.pos = if self.screen == Screen::Deck {
            0
        } else {
            self.pos.min(self.indices.len().saturating_sub(1))
        };
    }
    pub fn switch(&mut self, s: Screen) {
        self.screen = s;
        self.pos = 0;
        self.rebuild();
    }
    pub fn decide(&mut self, c: Choice) -> bool {
        if self.screen != Screen::Deck || (c == Choice::Queue && self.pending.len() >= LIMIT) {
            return false;
        }
        let Some(key) = self.current().map(|f| f.key.clone()) else {
            return false;
        };
        self.choices.insert(key.clone(), c);
        self.history.push(key);
        if c == Choice::Queue {
            self.pending.push(self.indices[self.pos])
        }
        self.pos += 1;
        true
    }
    pub fn undo(&mut self) {
        while let Some(key) = self.history.pop() {
            if self.choices.remove(&key).is_some() {
                if let Some(f) = self.items.iter().find(|f| f.key == key && !f.trash) {
                    if !f.matches(self.filter) {
                        self.filter = 0;
                    }
                    self.switch(Screen::Deck);
                    return;
                }
            }
        }
    }
    pub fn unqueue(&mut self) {
        if self.screen == Screen::Review {
            if let Some(f) = self.current() {
                let k = f.key.clone();
                self.choices.remove(&k);
                self.history.retain(|h| h != &k);
            }
            self.rebuild();
            if self.pending.is_empty() {
                self.switch(Screen::Deck)
            }
        }
    }
    pub fn reset_kept(&mut self) {
        self.choices.retain(|_, v| *v == Choice::Queue);
        self.history.retain(|k| self.choices.contains_key(k));
        self.switch(Screen::Deck);
    }
    pub fn planned(&self) -> Vec<Item> {
        match self.screen {
            Screen::Deck => vec![],
            Screen::Review => self
                .pending
                .iter()
                .take(LIMIT)
                .map(|&i| self.items[i].clone())
                .collect(),
            Screen::Bin => self.current().cloned().into_iter().collect(),
        }
    }
    pub fn load(&mut self, data: &str) {
        for line in data.lines() {
            if let Some((code, k)) = line.split_once(' ') {
                let supported = k.starts_with("content://media/") || k.starts_with("ph://");
                if !supported || self.choices.contains_key(k) {
                    continue;
                }
                let c = match code {
                    "K" => Choice::Keep,
                    "Q" => Choice::Queue,
                    _ => continue,
                };
                self.choices.insert(k.into(), c);
                self.history.push(k.into());
            }
        }
    }
    pub fn save(&self) -> String {
        let mut result = String::new();
        for k in &self.history {
            if let Some(c) = self.choices.get(k) {
                result.push_str(if *c == Choice::Keep { "K " } else { "Q " });
                result.push_str(k);
                result.push('\n');
            }
        }
        result
    }
    pub fn reconcile(&mut self) {
        for f in self.items.iter().filter(|i| i.trash) {
            self.choices.remove(&f.key);
        }
        self.history.retain(|k| self.choices.contains_key(k));
        self.rebuild();
        if self.screen == Screen::Review && self.pending.is_empty() {
            self.switch(Screen::Deck)
        }
    }
}
pub fn unchanged(expected: &[Item], now: &[Item]) -> bool {
    !expected.is_empty()
        && expected.len() <= LIMIT
        && expected
            .iter()
            .all(|old| now.iter().any(|f| f.key == old.key && f.trash == old.trash))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn demo(n: usize) -> Deck {
        let mut d = Deck::default();
        for i in 0..n {
            let mut f = Item {
                uri: format!("content://media/external/images/media/{i}"),
                video: i % 2 == 1,
                ..Default::default()
            };
            f.identify();
            d.items.push(f);
        }
        d.rebuild();
        d
    }
    #[test]
    fn directions() {
        assert_eq!(swipe(100., 2., 300.), Some(Choice::Keep));
        assert_eq!(swipe(-85., 30., 300.), Some(Choice::Queue));
        assert_eq!(swipe(-85., 100., 300.), None);
        assert_eq!(swipe(-60., 1., 300.), None);
    }
    #[test]
    fn swipe_has_no_media_effect() {
        let mut d = demo(2);
        d.decide(Choice::Queue);
        d.decide(Choice::Keep);
        assert!(d.items.iter().all(|i| !i.trash));
        assert!(d.planned().is_empty());
        d.undo();
        assert!(d.current().unwrap().video);
        d.undo();
        assert!(d.pending.is_empty());
    }
    #[test]
    fn cancellation_and_restart() {
        let mut d = demo(3);
        d.decide(Choice::Keep);
        d.decide(Choice::Queue);
        d.switch(Screen::Review);
        let plan = d.planned();
        d.reconcile();
        assert_eq!(d.pending.len(), 1);
        let mut other = demo(3);
        other.load(&d.save());
        other.switch(Screen::Review);
        assert!(unchanged(&plan, &other.items));
        other.unqueue();
        assert!(other.pending.is_empty());
        assert_eq!(other.choices.len(), 1);
    }
    #[test]
    fn check_identity_before_trash() {
        let mut d = demo(2);
        d.decide(Choice::Queue);
        d.switch(Screen::Review);
        let plan = d.planned();
        d.items[0].generation += 1;
        d.items[0].identify();
        assert!(!unchanged(&plan, &d.items));
        d.reconcile();
        assert!(d.pending.is_empty());
    }
    #[test]
    fn bounded_batch() {
        let mut d = demo(150);
        for _ in 0..100 {
            assert!(d.decide(Choice::Queue));
        }
        assert!(!d.decide(Choice::Queue));
        d.switch(Screen::Review);
        assert_eq!(d.planned().len(), 100);
        assert!(!unchanged(&d.items, &d.items));
    }
    #[test]
    fn filters_and_restore() {
        let mut d = demo(5);
        d.items[1].trash = true;
        d.filter = 2;
        d.rebuild();
        assert_eq!(d.total, 1);
        d.switch(Screen::Bin);
        assert_eq!(d.planned().len(), 1);
        assert!(d.current().unwrap().trash);
        d.items[1].trash = false;
        d.switch(Screen::Deck);
        assert_eq!(d.total, 2);
    }
    #[test]
    fn reset_preserves_queue() {
        let mut d = demo(2);
        d.decide(Choice::Keep);
        d.decide(Choice::Queue);
        d.reset_kept();
        assert_eq!(d.pending.len(), 1);
        assert_eq!(d.current().unwrap().key, d.items[0].key);
    }

    #[test]
    fn resume_keeps_next_card() {
        let mut d = demo(5);
        d.decide(Choice::Keep);
        d.decide(Choice::Queue);
        let expected = d.current().unwrap().key.clone();
        d.reconcile();
        assert_eq!(d.current().unwrap().key, expected);
        assert_eq!(d.indices.len(), 3);
        assert_eq!(d.pos, 0);
    }
    #[test]
    fn trash_clears_old_decisions() {
        let mut d = demo(2);
        d.decide(Choice::Queue);
        d.items[0].trash = true;
        d.reconcile();
        assert!(d.pending.is_empty());
        assert!(d.history.is_empty());
        d.items[0].trash = false;
        d.reconcile();
        assert_eq!(d.total, 2);
    }
    #[test]
    fn no_action_without_valid_selection() {
        assert!(!unchanged(&[], &[]));
        let mut d = demo(2);
        d.decide(Choice::Queue);
        d.switch(Screen::Review);
        assert!(!unchanged(&d.planned(), &[]));
        let old = d.planned();
        d.items[0].trash = true;
        assert!(!unchanged(&old, &d.items));
    }
    #[test]
    fn ios_ph_uris_persist() {
        let mut d = Deck::default();
        let mut item = Item {
            uri: "ph://AB12CD34-5678-90EF-1234-567890ABCDEF/L0/001".into(),
            name: "IMG_1001.HEIC".into(),
            size: 2_400_000,
            ..Default::default()
        };
        item.identify();
        d.items.push(item);
        d.rebuild();
        assert!(d.decide(Choice::Queue));
        let saved = d.save();
        let mut restored = Deck {
            items: d.items.clone(),
            ..Default::default()
        };
        restored.load(&saved);
        restored.switch(Screen::Review);
        assert_eq!(restored.pending.len(), 1);
        assert_eq!(restored.planned()[0].uri, d.items[0].uri);
    }
}
