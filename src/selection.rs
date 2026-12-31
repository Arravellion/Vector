// Weak identities survive reordering without keeping discarded images resident.
#[derive(Default)]
struct Selection {
    keys: Vec<Weak<Payload>>,
    undo: Vec<(usize, Clip)>,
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
        self.undo.clear();
        for i in (0..h.0.len()).rev() {
            let c = &h.0[i];
            if !c.pin && one.map_or_else(|| self.selected(c), |j| j == i) {
                self.undo.push((i, h.0.remove(i)));
            }
        }
        self.keys.clear();
    }
    fn restore(&mut self, h: &mut History, p: &Prefs) -> bool {
        let mut changed = false;
        let mut used = h.0.iter().map(|c| c.data.len()).sum::<usize>();
        for (i, c) in self.undo.drain(..).rev() {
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
