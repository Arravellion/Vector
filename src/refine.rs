// A deadline refers only to the local history entry, never to the Windows clipboard.
fn remaining(c: &Clip, age: u64, short: bool, t: u64) -> Option<u64> {
    if c.pin {
        return None;
    }
    let global = if short && c.private { 60 } else { age };
    let end = if global == 0 {
        u64::MAX
    } else {
        c.created.saturating_add(global)
    };
    let end = end.min(c.until.unwrap_or(u64::MAX));
    (end != u64::MAX).then(|| end.saturating_sub(t))
}
fn expand_template(raw: &str, date: &str, time: &str) -> String {
    let mut parts = date.split('-');
    raw.replace("{{date}}", date)
        .replace("{{time}}", time)
        .replace("{{datetime}}", &format!("{date} {time}"))
        .replace("{{year}}", parts.next().unwrap_or(""))
        .replace("{{month}}", parts.next().unwrap_or(""))
        .replace("{{day}}", parts.next().unwrap_or(""))
}
fn email_match(text: &str) -> bool {
    let Some((user, host)) = text.trim().trim_start_matches("mailto:").split_once('@') else {
        return false;
    };
    !user.is_empty()
        && !host.contains('@')
        && host
            .split_once('.')
            .is_some_and(|(a, b)| !a.is_empty() && !b.is_empty())
        && !text.trim().contains(char::is_whitespace)
}
fn inspection(c: &Clip) -> String {
    match c.format {
        13 => c
            .data
            .read(|b| {
                let mut chars = 0;
                let mut words = 0;
                let mut lines = 1;
                let mut in_word = false;
                let mut cr = false;
                for ch in char::decode_utf16(
                    b.chunks_exact(2)
                        .map(|v| u16::from_le_bytes([v[0], v[1]]))
                        .take_while(|v| *v != 0),
                ) {
                    let x = ch.unwrap_or(char::REPLACEMENT_CHARACTER);
                    chars += 1;
                    if !x.is_whitespace() && !in_word {
                        words += 1
                    }
                    in_word = !x.is_whitespace();
                    if x == '\r' || x == '\n' && !cr {
                        lines += 1
                    }
                    cr = x == '\r';
                }
                format!("{chars} chars · {words} words · {lines} lines")
            })
            .unwrap_or_default(),
        8 => format!("{} · {:.1} MiB", c.label, c.data.len() as f64 / MB as f64),
        _ => format!("{} files", c.paths().map_or(0, |v| v.len())),
    }
}
#[cfg(test)]
mod refinement_tests {
    use super::*;
    fn clip(s: &str) -> Clip {
        Clip::new(
            13,
            s.encode_utf16()
                .chain([0])
                .flat_map(u16::to_le_bytes)
                .collect(),
        )
        .unwrap()
    }
    #[test]
    fn expiry_respects_shorter_limit() {
        let mut c = clip("abc");
        c.created = 10;
        c.until = Some(100);
        assert_eq!(remaining(&c, 0, false, 80), Some(20));
        assert_eq!(remaining(&c, 30, false, 80), Some(0));
        c.private = true;
        assert_eq!(remaining(&c, 0, true, 70), Some(0));
        c.pin = true;
        assert_eq!(remaining(&c, 1, true, 500), None);
    }
    #[test]
    fn temporary_excluded_from_checkpoint() {
        let mut c = clip("abc");
        c.until = Some(100);
        let mut h = History::default();
        h.0.push(c);
        assert_eq!(h.archive(true).unwrap().len(), 4);
    }
    #[test]
    fn templates_are_literal() {
        assert_eq!(
            expand_template("{{date}} {{time}} {{path}}", "2027-01-02", "10:23"),
            "2027-01-02 10:23 {{path}}"
        );
    }
    #[test]
    fn inspect_unicode() {
        assert_eq!(
            inspection(&clip("A 🐈\r\nB")),
            "6 chars · 3 words · 2 lines"
        );
    }
    #[test]
    fn email_addresses() {
        assert!(email_match("a+b@example.org"));
        assert!(!email_match("a@b"));
        assert!(!email_match("some a@b.com"));
    }
    #[test]
    fn pin_order_survives_duplicate() {
        let mut h = History::default();
        h.add(clip("saved"));
        h.0[0].pin = true;
        h.add(clip("new"));
        h.0[0].pin = true;
        h.add(clip("saved"));
        assert_eq!(h.0[0].copies, 2);
        assert_eq!(h.pinned_indices(), vec![1, 0]);
        let saved = History::decode(&h.encode().unwrap()).unwrap();
        assert_eq!(&*saved.0[0].label, "new");
        h.arrange(0, 1);
        assert_eq!(h.pinned_indices(), vec![0, 1]);
    }
}

impl History {
    // History is chronological. Favorite order lives in the existing pin archive order.
    fn pinned_indices(&self) -> Vec<usize> {
        let mut pins: Vec<_> = self
            .0
            .iter()
            .enumerate()
            .filter_map(|(i, c)| c.pin.then_some(i))
            .collect();
        pins.sort_by_key(|&i| self.0[i].rank);
        pins
    }
    fn arrange(&mut self, src: usize, dest: usize) {
        let mut pins = self.pinned_indices();
        if let (Some(i), Some(j)) = (
            pins.iter().position(|&x| x == src),
            pins.iter().position(|&x| x == dest),
        ) {
            pins.remove(i);
            pins.insert(j, src);
        }
        for (n, i) in pins.into_iter().enumerate() {
            self.0[i].rank = (n + 1) as u8;
        }
    }
}
#[test]
fn filter_temporary_and_masked() {
    let mut h = History::default();
    for s in ["a@b.org", "b@c.org", "a@b.dev"] {
        let mut c = Clip::new(
            13,
            s.encode_utf16()
                .chain([0])
                .flat_map(u16::to_le_bytes)
                .collect(),
        )
        .unwrap();
        c.private = s.starts_with('b');
        if s.ends_with(".org") {
            c.until = Some(120);
        }
        h.add(c);
    }
    let mut cache = SearchCache::default();
    for (q, mask, n) in [
        ("#email #temporary", true, 1),
        ("#sensitive", true, 0),
        ("#sensitive", false, 1),
        ("#email", false, 3),
    ] {
        cache.refresh(&h, &q.encode_utf16().collect::<Vec<_>>(), false, mask);
        assert_eq!(cache.result.len(), n);
    }
}

#[test]
fn extended_template_tokens() {
    assert_eq!(
        expand_template(
            "{{year}}/{{month}}/{{day}} {{datetime}} {{other}}",
            "2027-01-02",
            "08:59"
        ),
        "2027/01/02 2027-01-02 08:59 {{other}}"
    );
}
#[test]
fn credentials_and_verification_messages_are_masked() {
    for s in [
        "Authorization: test",
        "kode verifikasi 554433",
        "client_secret=example",
        "otp: 4242",
        "glpat-example",
    ] {
        assert!(sensitive(s));
    }
    assert!(!sensitive("notes for Monday"));
}
