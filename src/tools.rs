fn facet(token: &str) -> u8 {
    match token {
        "#image" | "#file" | "#video" | "#text" => 1,
        "#link" | "#code" | "#color" | "#email" => 2,
        "#temporary" => 10,
        "#sensitive" => 11,
        "#today" | "#week" | "#yesterday" => 3,
        "#work" | "#ideas" | "#personal" => 4,
        "#duplicate" => 6,
        "#large" => 7,
        "#pin" => 8,
        _ if token.starts_with('+') => 4,
        _ if token.starts_with('@') || token.starts_with("app:") => 5,
        _ if token.starts_with("on:") => 3,
        _ if token.starts_with("size:") => 7,
        _ if token.starts_with("ext:") => 9,
        _ => 0,
    }
}
fn toggle_filter(old: &str, tag: &str) -> String {
    let group = facet(tag);
    let mut words: Vec<_> = old
        .split_whitespace()
        .filter(|s| {
            if tag.is_empty() {
                facet(s) == 0
            } else {
                facet(s) != group
            }
        })
        .collect();
    if !tag.is_empty() && !old.split_whitespace().any(|s| s == tag) {
        words.insert(0, tag)
    }
    words.join(" ")
}
fn merge_lines(lines: &[String], id: usize, custom: &str) -> String {
    match id {
        70 => lines.join(" "),
        71 => lines.join(", "),
        72 => lines.join("\t"),
        73 | 74 => lines
            .iter()
            .enumerate()
            .map(|(i, v)| {
                if id == 73 {
                    format!("{}. {v}", i + 1)
                } else {
                    format!("- {v}")
                }
            })
            .collect::<Vec<_>>()
            .join("\r\n"),
        75 => lines.join(custom),
        _ => lines.join("\r\n"),
    }
}
fn transform(text: &str, id: usize) -> Option<String> {
    let s = text.trim();
    Some(match id {
        80 => {
            let mut seen = std::collections::HashSet::new();
            text.lines()
                .filter(|s| seen.insert(*s))
                .collect::<Vec<_>>()
                .join("\r\n")
        }
        81 => {
            let n = text
                .lines()
                .filter(|l| !l.trim().is_empty())
                .map(|l| l.len() - l.trim_start_matches([' ', '\t']).len())
                .min()
                .unwrap_or(0);
            text.lines()
                .map(|s| s.get(n..).unwrap_or(""))
                .collect::<Vec<_>>()
                .join("\r\n")
        }
        82 | 83 => {
            let v = json::parse(s).ok()?;
            if id == 82 {
                v.pretty(2)
            } else {
                v.dump()
            }
        }
        84 => {
            if !is_link(s) {
                return None;
            }
            let authority = s
                .split_once("://")?
                .1
                .split(['/', '?', '#'])
                .next()?
                .rsplit('@')
                .next()?;
            if authority.starts_with('[') {
                authority.split_once(']')?.0.to_owned() + "]"
            } else {
                authority.split(':').next()?.to_ascii_lowercase()
            }
        }
        85..=87 => {
            let n = hex_color(s)?;
            let [r, g, b] = [(n >> 16) & 255, (n >> 8) & 255, n & 255];
            if id == 85 {
                format!("rgb({r}, {g}, {b})")
            } else if id == 86 {
                format!("#{n:06X}")
            } else {
                let [r, g, b] = [r, g, b].map(|x| x as f64 / 255.);
                let hi = r.max(g).max(b);
                let lo = r.min(g).min(b);
                let d = hi - lo;
                let l = (hi + lo) / 2.;
                let sat = if d == 0. {
                    0.
                } else {
                    d / (1. - (2. * l - 1.).abs())
                };
                let h = if d == 0. {
                    0.
                } else if hi == r {
                    ((g - b) / d).rem_euclid(6.)
                } else if hi == g {
                    (b - r) / d + 2.
                } else {
                    (r - g) / d + 4.
                };
                format!(
                    "hsl({}, {:.0}%, {:.0}%)",
                    (60. * h).round() as u32 % 360,
                    sat * 100.,
                    l * 100.
                )
            }
        }
        88 => s
            .trim_start_matches("mailto:")
            .split('?')
            .next()?
            .to_owned(),
        _ => return None,
    })
}
#[test]
fn filter_families_preserve_search() {
    let q = toggle_filter("#today @chrome sky", "#image");
    assert_eq!(q, "#image #today @chrome sky");
    assert_eq!(toggle_filter(&q, "#week"), "#week #image @chrome sky");
    assert_eq!(toggle_filter(&q, "#image"), "#today @chrome sky");
    assert_eq!(toggle_filter(&q, ""), "sky");
}
#[test]
fn text_tools() {
    assert_eq!(transform("#F00", 87).unwrap(), "hsl(0, 100%, 50%)");
    assert_eq!(transform("#abc", 85).unwrap(), "rgb(170, 187, 204)");
    assert_eq!(transform("a\nb\na", 80).unwrap(), "a\r\nb");
    assert_eq!(transform("  a\n   b", 81).unwrap(), "a\r\n b");
    assert_eq!(
        transform("https://test@Host.com:42/p", 84).unwrap(),
        "host.com"
    );
    assert!(transform("not json", 82).is_none());
    assert_eq!(
        merge_lines(&["one".into(), "two".into()], 73, ""),
        "1. one\r\n2. two"
    );
}

#[test]
fn favorite_labels_survive_and_search_without_changing_data() {
    let mut c = Clip::new(13, vec![65, 0, 0, 0]).unwrap();
    c.alias = Some("Catatan".into());
    c.pin = true;
    c.collection = 1;
    let data = History(vec![c]).encode().unwrap();
    assert_eq!(&data[..4], b"VCP4");
    let h = History::decode(&data).unwrap();
    assert_eq!(h.0[0].label.as_ref(), "A");
    let mut cache = SearchCache::default();
    cache.refresh(
        &h,
        &"catatan".encode_utf16().collect::<Vec<_>>(),
        false,
        true,
    );
    assert_eq!(cache.result, vec![0]);
    for i in 5..data.len() {
        assert!(History::decode(&data[..i]).is_none());
    }
}
