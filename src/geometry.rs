const WIDTH: i32 = 416;
const HEIGHT: i32 = 540;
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
