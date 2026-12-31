// All internal images use a packed 40-byte BI_RGB header, including restored pins.
fn normalize(mut b: Vec<u8>) -> Option<Vec<u8>> {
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
    if offset != 40 {
        b.copy_within(offset.., 40);
        b.truncate(b.len() - offset + 40);
        b[..4].copy_from_slice(&40u32.to_le_bytes());
        b[16..24].fill(0);
    }
    let (w, h) = dib(&b)?;
    b.truncate(40 + (w as usize * (b[14] as usize / 8)).next_multiple_of(4) * h as usize);
    Some(b)
}
fn decode_png(b: &[u8], cap: usize) -> Option<Vec<u8>> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(b));
    decoder.set_limits(png::Limits { bytes: cap });
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut r = decoder.read_info().ok()?;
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
            let d = normalize(b.clone()).unwrap();
            assert_eq!(d.len(), 44);
            assert_eq!(d[40], 99);
            assert_eq!(dib(&d), Some((1, 1)));
            b.pop();
            assert!(normalize(b).is_none());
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
