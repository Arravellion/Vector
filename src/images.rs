// All internal images use a packed 40-byte BI_RGB header, including restored pins.
fn bitmap_clip(b: &[u8], cap: usize, previous: Option<&Clip>) -> Option<Clip> {
    let word = |i: usize| Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?));
    let header = word(0)? as usize;
    if !matches!(header, 40 | 52 | 56 | 108 | 124) || b.len() < header || word(32)? != 0 {
        return None;
    }
    let offset = match word(16)? {
        0 => header,
        3 | 6 if word(40)? == 0xff0000 && word(44)? == 0xff00 && word(48)? == 255 => {
            if header == 40 {
                if word(16)? == 6 {
                    56
                } else {
                    52
                }
            } else {
                header
            }
        }
        _ => return None,
    };
    if offset > b.len() || (header == 124 && word(116)? != 0) {
        return None;
    }
    // Keep the original pixels borrowed until the history buffer owns them.
    let mut info: [u8; 40] = b[..40].try_into().ok()?;
    info[..4].copy_from_slice(&40u32.to_le_bytes());
    info[16..24].fill(0);
    let (w, h, len) = dib_dimensions(&info)?;
    if 40 + len > cap.min(LIMIT) {
        return None;
    }
    let pixels = b.get(offset..offset + len)?;
    if let Some(last) = previous.filter(|c| c.format == 8 && c.data.len() == 40 + len) {
        if last.data.sample == Payload::sample_parts(&info, pixels)
            && last
                .data
                .read(|old| old[..40] == info && &old[40..] == pixels)
                == Some(true)
        {
            return Some(Clip {
                pin: false,
                created: now(),
                ..last.clone()
            });
        }
    }
    Some(Clip {
        alias: None,
        until: None,
        rank: 0,
        #[cfg(windows)]
        origin: None,
        format: 8,
        data: Arc::new(Payload::from_parts(
            &info,
            std::borrow::Cow::Borrowed(pixels),
        )),
        label: format!("{w} × {h} px").into(),
        pin: false,
        created: now(),
        private: false,
        source: None,
        copies: 1,
        collection: 0,
        custom: None,
    })
}
fn png_reader(b: &[u8], cap: usize) -> Option<png::Reader<std::io::Cursor<&[u8]>>> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(b));
    decoder.set_limits(png::Limits { bytes: cap });
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let r = decoder.read_info().ok()?;
    let (w, h) = r.info().size();
    if !(1..=16384).contains(&w)
        || !(1..=16384).contains(&h)
        || r.info().animation_control.is_some()
    {
        return None;
    }
    let n = w as usize * h as usize;
    if 40 + n * 4 > cap || r.output_buffer_size()? > n * 4 {
        return None;
    }
    Some(r)
}
fn png_clip(mut bytes: Vec<u8>, cap: usize) -> Option<Clip> {
    let cap = cap.min(LIMIT);
    let (w, h) = png_reader(&bytes, cap)?.info().size();
    let len = 40 + w as usize * h as usize * 4;
    if bytes.len() >= len || len < 256 * 1024 {
        return Clip::new(8, decode_png(&bytes, cap)?);
    }
    // Windows may pad the clipboard allocation after IEND.
    let mut cursor = 8usize;
    let mut idat = false;
    loop {
        let chunk = bytes.get(cursor..cursor + 8)?;
        let size = u32::from_be_bytes(chunk[..4].try_into().ok()?) as usize;
        cursor = cursor.checked_add(12 + size)?;
        if cursor > bytes.len() {
            return None;
        }
        if &chunk[4..] == b"IDAT" {
            idat = true
        }
        if &chunk[4..] == b"IEND" {
            if size != 0 || !idat {
                return None;
            }
            break;
        }
    }
    bytes.truncate(cursor);
    let mut payload = Payload::new(bytes);
    payload.png = true;
    payload.length = len;
    Some(Clip {
        alias: None,
        until: None,
        rank: 0,
        #[cfg(windows)]
        origin: None,
        format: 8,
        data: Arc::new(payload),
        label: format!("{w} × {h} px").into(),
        created: now(),
        private: false,
        source: None,
        copies: 1,
        collection: 0,
        custom: None,
        pin: false,
    })
}
fn decode_png(b: &[u8], cap: usize) -> Option<Vec<u8>> {
    let mut r = png_reader(b, cap)?;
    let (w, h) = r.info().size();
    let n = w as usize * h as usize;
    let mut out = vec![0u8; 40 + n * 4];
    let info = r.next_frame(&mut out[40..]).ok()?;
    let step = info.color_type.samples();
    if info.buffer_size() != n * step
        || info.bit_depth != png::BitDepth::Eight
        || info.color_type == png::ColorType::Indexed
    {
        return None;
    }
    for i in (0..n).rev() {
        let j = 40 + i * step;
        let p = &out[j..j + step];
        let pixel = match *p {
            [v] => [v, v, v, 255],
            [v, a] => [v, v, v, a],
            [r, g, b] => [b, g, r, 255],
            [r, g, b, a] => [b, g, r, a],
            _ => return None,
        };
        out[40 + i * 4..44 + i * 4].copy_from_slice(&pixel);
    }
    out[..4].copy_from_slice(&40u32.to_le_bytes());
    out[4..8].copy_from_slice(&w.to_le_bytes());
    out[8..12].copy_from_slice(&(-(h as i32)).to_le_bytes());
    out[12] = 1;
    out[14] = 32;
    Some(out)
}
#[cfg(test)]
mod image_tests {
    use super::*;
    #[test]
    fn dib_variants() {
        for (header, offset, compression) in
            [(40, 40, 0), (40, 52, 3), (108, 108, 0), (124, 124, 3)]
        {
            let mut b = vec![0; offset + 4];
            b[0] = header;
            b[4] = 1;
            b[8..12].copy_from_slice(&(-1i32).to_le_bytes());
            b[12] = 1;
            b[14] = 32;
            b[16] = compression;
            if compression == 3 {
                b[42] = 255;
                b[45] = 255;
                b[48] = 255;
            }
            b[offset] = 99;
            let clip = bitmap_clip(&b, LIMIT, None).unwrap();
            let d = clip.data.read(|v| v.to_vec()).unwrap();
            assert_eq!(d.len(), 44);
            assert_eq!(d[40], 99);
            assert_eq!(dib(&d), Some((1, 1)));
            b.pop();
            assert!(bitmap_clip(&b, LIMIT, None).is_none());
        }
    }
    #[test]
    fn png_color_and_size() {
        let mut bytes = vec![];
        {
            let mut enc = png::Encoder::new(&mut bytes, 2, 1);
            enc.set_color(png::ColorType::Rgb);
            enc.set_depth(png::BitDepth::Eight);
            enc.write_header()
                .unwrap()
                .write_image_data(&[1, 2, 3, 4, 5, 6])
                .unwrap();
        }
        let b = decode_png(&bytes, MB).unwrap();
        assert_eq!(&b[40..], &[3, 2, 1, 255, 6, 5, 4, 255]);
        assert!(decode_png(&bytes, 47).is_none());
        assert!(decode_png(&bytes[..20], MB).is_none());
    }
    #[test]
    fn uhd_fits() {
        assert!(3840 * 2160 * 4 + 40 <= Prefs::default().single());
    }
}

#[test]
fn repeat_capture_reuses_only_exact_pixels() {
    let mut b = vec![0; 40 + 1024 * 512 * 4];
    b[0] = 40;
    b[5] = 4;
    b[9] = 2;
    b[12] = 1;
    b[14] = 32;
    let mut first = bitmap_clip(&b, LIMIT, None).unwrap();
    first.pin = true;
    let second = bitmap_clip(&b, LIMIT, Some(&first)).unwrap();
    assert!(Arc::ptr_eq(&first.data, &second.data));
    assert!(!second.pin);
    b[12345] = 1;
    let changed = bitmap_clip(&b, LIMIT, Some(&first)).unwrap();
    assert_ne!(first.data, changed.data);
    assert_eq!(changed.data, Arc::new(Payload::new(b.clone())));
    assert!(bitmap_clip(&b, b.len() - 1, None).is_none());
}
#[test]
fn bitmap_exact_stride_and_padding() {
    let mut b = vec![0; 160];
    b[0] = 124;
    b[4] = 3;
    b[8] = 2;
    b[12] = 1;
    b[14] = 24;
    b[147] = 99;
    let clip = bitmap_clip(&b, 64, None).unwrap();
    assert_eq!(clip.data.len(), 64);
    assert_eq!(clip.data.read(|v| v[63]), Some(99));
    assert!(bitmap_clip(&b[..147], LIMIT, None).is_none());
}

#[cfg(test)]
#[test]
fn lazy_png_round_trip() {
    let mut bytes = vec![];
    {
        let mut enc = png::Encoder::new(&mut bytes, 1024, 512);
        enc.set_color(png::ColorType::Rgb);
        enc.write_header()
            .unwrap()
            .write_image_data(&vec![62; 1024 * 512 * 3])
            .unwrap();
    }
    assert!(png_clip(bytes[..bytes.len() - 4].to_vec(), LIMIT).is_none());
    assert!(png_clip(bytes.clone(), MB).is_none());
    let mut c = png_clip(bytes.clone(), LIMIT).unwrap();
    assert!(c.data.png);
    assert_eq!(c.data.len(), 40 + 1024 * 512 * 4);
    assert_eq!(c.data.stored(|b| b.len()), Some(bytes.len()));
    assert_eq!(c.data, png_clip(bytes, LIMIT).unwrap().data);
    assert_eq!(MiniCache::default().get(&c).unwrap().bgra[0], 62);
    c.pin = true;
    let encoded = History(vec![c.clone()]).encode().unwrap();
    let loaded = History::decode(&encoded).unwrap();
    assert_eq!(c.data, loaded.0[0].data);
    assert!(!loaded.0[0].data.png);
}

// Export one scanline at a time. DIB data may be bottom-up or use padded BGR.
fn save_png(dib_bytes: &[u8], out: impl std::io::Write) -> Option<()> {
    use std::io::Write;
    let (width, height) = dib(dib_bytes)?;
    let (w, h) = (width as usize, height as usize);
    let step = usize::from(dib_bytes[14]) / 8;
    let stride = (w * step).next_multiple_of(4);
    let top_down = dib_bytes[11] & 128 != 0;
    let alpha = step == 4
        && dib_bytes[40..40 + stride * h]
            .chunks_exact(4)
            .any(|p| p[3] != 0);
    let mut enc = png::Encoder::new(out, w as u32, h as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().ok()?;
    let mut stream = writer.stream_writer().ok()?;
    let mut row = vec![0; w * 4];
    for y in 0..h {
        let offset = 40 + stride * if top_down { y } else { h - 1 - y };
        for (dst, bgr) in row
            .chunks_exact_mut(4)
            .zip(dib_bytes[offset..offset + step * w].chunks_exact(step))
        {
            dst.copy_from_slice(&[bgr[2], bgr[1], bgr[0], if alpha { bgr[3] } else { 255 }]);
        }
        stream.write_all(&row).ok()?;
    }
    stream.finish().ok()?;
    writer.finish().ok()
}
#[test]
fn export_padded_bottom_up() {
    let mut d = vec![0; 40];
    d[0] = 40;
    d[4] = 1;
    d[8] = 2;
    d[12] = 1;
    d[14] = 24;
    d.extend([0, 0, 255, 0, 255, 0, 0, 0]);
    let mut png = Vec::new();
    save_png(&d, &mut png).unwrap();
    assert_eq!(
        &decode_png(&png, MB).unwrap()[40..],
        &[255, 0, 0, 255, 0, 0, 255, 255]
    );
}
