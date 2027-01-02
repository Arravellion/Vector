const WIDTH: i32 = 416;
const HEIGHT: i32 = 463;
const ROWS: usize = 5;
const ROW_H: i32 = 57;
const FOOT: i32 = 136 + ROWS as i32 * ROW_H;
fn px(v: i32, dpi: u32) -> i32 {
    ((v as i64 * dpi as i64 + 48) / 96) as i32
}
fn units(v: i32, dpi: u32) -> i32 {
    (v * 96).div_euclid(dpi.max(1) as i32)
}
fn caret_origin(
    p: (i32, i32),
    top: i32,
    area: (i32, i32, i32, i32),
    size: (i32, i32),
    gap: i32,
) -> (i32, i32) {
    let (l, t, r, b) = area;
    let (w, h) = size;
    let y = if p.1 + gap + h <= b {
        p.1 + gap
    } else {
        top - gap - h
    };
    (p.0.min(r - w).max(l), y.min(b - h).max(t))
}
#[cfg(test)]
#[test]
fn dpi_and_caret() {
    for d in [96, 120, 144, 168, 192] {
        for x in 0..WIDTH {
            assert!((units(px(x, d), d) - x).abs() <= 1);
        }
        assert_eq!(units(px(WIDTH, d), d), WIDTH)
    }
    assert_eq!(
        caret_origin((980, 750), 730, (0, 0, 1000, 800), (416, 540), 8),
        (584, 182)
    );
    assert_eq!(
        caret_origin((-800, 23), 8, (-900, 0, 0, 900), (416, 540), 8),
        (-800, 31)
    );
}
fn fit_scale(request: u32, width: i32, height: i32) -> u32 {
    request
        .min((width.max(1) as u32 * 96) / WIDTH as u32)
        .min((height.max(1) as u32 * 96) / HEIGHT as u32)
        .max(1)
}
#[cfg(test)]
#[test]
fn fit_small_display() {
    for (w, h) in [(1366, 720), (1920, 1040), (768, 1024)] {
        let d = fit_scale(192, w, h);
        assert!(px(WIDTH, d) <= w && px(HEIGHT, d) <= h);
    }
}

fn animation_frame(seconds: f32, delta: i32) -> (i32, u8) {
    let remaining = (1.0 - seconds / 0.115).clamp(0., 1.);
    // Critically damped travel, normalized to land exactly at the end.
    let t = 1. - remaining;
    let tail = 9.0 * (-8.0f32).exp();
    let y = (delta as f32 * ((1. + 8. * t) * (-8. * t).exp() - tail) / (1. - tail)).round() as i32;
    let alpha = 255 - (73. * remaining * remaining).ceil() as u8;
    (y, alpha)
}
fn shade_between(a: u32, b: u32, amount: f32) -> u32 {
    let t = (amount.clamp(0., 1.) * 256.) as u32;
    let channel =
        |shift: u32| ((((a >> shift) & 255) * (256 - t) + ((b >> shift) & 255) * t) >> 8) << shift;
    channel(0) | channel(8) | channel(16)
}
#[cfg(test)]
#[test]
fn motion_reaches_exact_target() {
    for dy in [-22, 0, 10, 25] {
        let mut prev = (dy, 182);
        for i in 0..=160 {
            let frame = animation_frame(i as f32 / 1000., dy);
            assert!(frame.0.abs() <= prev.0.abs() && frame.1 >= prev.1);
            prev = frame;
        }
        assert_eq!(prev, (0, 255));
    }
    assert_eq!(shade_between(0, 0x102030, 0.5), 0x081018);
}

// A reversal starts at the current shade. No frame counter or idle clock.
fn ease(t: f32) -> f32 {
    let r = 1. - t.clamp(0., 1.);
    1. - r * r * r
}
#[test]
fn motion_bounds() {
    assert_eq!(ease(-1.), 0.);
    assert_eq!(ease(0.5), 0.875);
    assert_eq!(ease(1.1), 1.);
}

fn list_phase(ms: f32) -> (f32, f32, f32) {
    (
        ease(ms / 100.),
        ease((ms - 30.) / 140.),
        ease((ms - 50.) / 120.),
    )
}
#[test]
fn removal_closes_gap_without_overshoot() {
    assert_eq!(list_phase(0.), (0., 0., 0.));
    assert_eq!(list_phase(170.), (1., 1., 1.));
    for i in 0..180 {
        let (a, b, c) = list_phase(i as f32);
        let (d, e, f) = list_phase((i + 1) as f32);
        assert!(a <= d && b <= e && c <= f && d <= 1. && e <= 1. && f <= 1.);
    }
}
