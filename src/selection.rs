// Weak identities survive reordering without keeping discarded images resident.
#[derive(Default)]
struct Selection {
    keys: Vec<Weak<Payload>>,
    undo: Vec<Vec<(usize, Clip)>>,
}
impl Selection {
    fn selected(&self, c: &Clip) -> bool {
        self.keys.iter().any(|k| k.as_ptr() == Arc::as_ptr(&c.data))
    }
    fn toggle(&mut self, c: &Clip) {
        if c.pin {
            return;
        }
        if self.selected(c) {
            self.keys.retain(|k| k.as_ptr() != Arc::as_ptr(&c.data))
        } else {
            self.keys.push(Arc::downgrade(&c.data))
        }
    }
    fn remove(&mut self, h: &mut History, one: Option<usize>) {
        let mut group = Vec::new();
        for i in (0..h.0.len()).rev() {
            let c = &h.0[i];
            if !c.pin && one.map_or_else(|| self.selected(c), |j| j == i) {
                let removed = h.0.remove(i);
                if !removed.private {
                    group.push((i, removed));
                }
            }
        }
        self.keys.clear();
        if !group.is_empty() {
            self.undo.push(group);
            while self.undo.len() > 3
                || self
                    .undo
                    .iter()
                    .flatten()
                    .map(|(_, c)| c.data.len())
                    .sum::<usize>()
                    > 4 * MB
            {
                self.undo.remove(0);
            }
        }
    }
    fn restore(&mut self, h: &mut History, p: &Prefs) -> bool {
        let mut changed = false;
        let mut used = h.0.iter().map(|c| c.data.len()).sum::<usize>();
        let Some(group) = self.undo.pop() else {
            return false;
        };
        for (i, c) in group.into_iter().rev() {
            if remaining(&c, TIMEOUT[p.v[15]] * 60, p.expire_private, now()) == Some(0) {
                continue;
            }
            if h.0.len() >= p.count()
                || used + c.data.len() > p.limit()
                || c.data.len() > p.single()
                || h.0.iter().any(|v| v.format == c.format && v.data == c.data)
            {
                continue;
            }
            used += c.data.len();
            h.0.insert(i.min(h.0.len()), c);
            changed = true;
        }
        changed
    }
}
#[cfg(test)]
#[test]
fn selection_tracks_reordering_and_preserves_pins() {
    let mut h = History::default();
    let mut s = Selection::default();
    for b in b"abc" {
        h.add(Clip::new(13, vec![*b, 0, 0, 0]).unwrap());
    }
    h.0[1].pin = true;
    for c in &h.0 {
        s.toggle(c)
    }
    assert_eq!(s.keys.len(), 2);
    h.0.reverse();
    let before = h.0.clone();
    s.remove(&mut h, None);
    assert_eq!(h.0.len(), 1);
    assert!(h.0[0].pin);
    assert!(s.restore(&mut h, &Prefs::default()));
    assert_eq!(before, h.0);
    s.remove(&mut h, Some(0));
    h.add(before[0].clone());
    assert!(!s.restore(&mut h, &Prefs::default()));
    assert_eq!(h.0.len(), 3);
}

fn collection_name(input: &str) -> Option<String> {
    let name = input.trim().to_ascii_lowercase();
    ((1..=24).contains(&name.len())
        && name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-'))
    .then_some(name)
}
impl Selection {
    fn ordered<'a>(&self, h: &'a History, mask: bool) -> Option<Vec<&'a Clip>> {
        self.keys
            .iter()
            .map(|key| {
                h.0.iter().find(|c| {
                    key.as_ptr() == Arc::as_ptr(&c.data) && !c.pin && !(mask && c.private)
                })
            })
            .collect()
    }
}

#[test]
fn ordered_paste_follows_click_order_and_excludes_masked() {
    let mut h = History::default();
    for x in 65..68 {
        h.add(Clip::new(13, vec![x, 0, 0, 0]).unwrap());
    }
    let mut sel = Selection::default();
    sel.toggle(&h.0[2]);
    sel.toggle(&h.0[0]);
    h.0.swap(0, 1);
    let labels = sel
        .ordered(&h, true)
        .unwrap()
        .into_iter()
        .map(|c| &*c.label)
        .collect::<Vec<_>>();
    assert_eq!(labels, ["A", "C"]);
    h.0[1].private = true;
    assert!(sel.ordered(&h, true).is_none());
    h.0.remove(1);
    assert!(sel.ordered(&h, false).is_none());
}

#[test]
fn named_pin_survives_save_and_duplicate() {
    assert!(collection_name("two words").is_none());
    assert!(collection_name(&"x".repeat(25)).is_none());
    let mut c = Clip::new(13, vec![65, 0, 0, 0]).unwrap();
    c.pin = true;
    c.custom = Some(collection_name("  Lab_9 ").unwrap().into());
    let mut h = History::default();
    h.add(c);
    let b = h.encode().unwrap();
    assert!(b.starts_with(b"VCP3"));
    for n in 5..b.len() {
        assert!(History::decode(&b[..n]).is_none())
    }
    let mut h = History::decode(&b).unwrap();
    h.add(Clip::new(13, vec![65, 0, 0, 0]).unwrap());
    assert_eq!(h.0[0].custom.as_deref(), Some("lab_9"));
    h.0[0].source = Some("lab editor".into());
    let mut search = SearchCache::default();
    for (q, n) in [
        ("+lab", 1),
        ("+=lab", 0),
        ("+=lab_9", 1),
        ("@=lab", 0),
        ("@=lab_editor", 1),
    ] {
        search.refresh(&h, &q.encode_utf16().collect::<Vec<_>>(), false, false);
        assert_eq!(search.result.len(), n);
    }
}

#[test]
fn undo_clear_preserves_payload_identity() {
    let mut h = History::default();
    for v in b"abc" {
        h.add(Clip::new(13, vec![*v, 0, 0, 0]).unwrap());
    }
    h.0[1].pin = true;
    let snapshot = h.clone();
    let mut s = Selection::default();
    for c in &h.0 {
        s.toggle(c);
    }
    s.remove(&mut h, None);
    assert_eq!(h.0.len(), 1);
    assert!(h.0[0].pin);
    assert!(s.restore(&mut h, &Prefs::default()));
    for (a, b) in h.0.iter().zip(&snapshot.0) {
        assert!(Arc::ptr_eq(&a.data, &b.data));
    }
}

#[test]
fn undo_is_bounded_and_skips_private_and_expired() {
    let mut h = History::default();
    let mut s = Selection::default();
    for b in b"abcdef" {
        h.add(Clip::new(13, vec![*b, 0, 0, 0]).unwrap());
    }
    h.0[0].private = true;
    s.remove(&mut h, Some(0));
    assert!(s.undo.is_empty());
    for _ in 0..4 {
        s.remove(&mut h, Some(0));
    }
    assert_eq!(s.undo.len(), 3);
    s.undo.last_mut().unwrap()[0].1.until = Some(1);
    assert!(!s.restore(&mut h, &Prefs::default()));
    assert!(s.restore(&mut h, &Prefs::default()));
    assert!(s.restore(&mut h, &Prefs::default()));
    assert!(!s.restore(&mut h, &Prefs::default()));
}
