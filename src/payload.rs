#[cfg(windows)]
mod mapped {
    use std::{
        os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
        ptr::null,
    };
    use windows_sys::Win32::{Foundation::INVALID_HANDLE_VALUE, System::Memory::*};
    #[derive(Debug)]
    pub struct Section(OwnedHandle, usize);
    pub struct View(MEMORY_MAPPED_VIEW_ADDRESS, usize);
    impl Section {
        // Unnamed page-file section. Only construction has a writable view.
        pub fn new(header: &[u8], bytes: &[u8]) -> Option<Self> {
            let length = header.len() + bytes.len();
            unsafe {
                let handle = CreateFileMappingW(
                    INVALID_HANDLE_VALUE,
                    null(),
                    PAGE_READWRITE,
                    0,
                    length as u32,
                    null(),
                );
                if handle.is_null() {
                    return None;
                }
                let section = Self(OwnedHandle::from_raw_handle(handle), length);
                let view = section.map(FILE_MAP_WRITE)?;
                let dst = view.0.Value.cast::<u8>();
                std::ptr::copy_nonoverlapping(header.as_ptr(), dst, header.len());
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), dst.add(header.len()), bytes.len());
                drop(view);
                Some(section)
            }
        }
        fn map(&self, access: FILE_MAP) -> Option<View> {
            let v = unsafe { MapViewOfFile(self.0.as_raw_handle(), access, 0, 0, self.1) };
            if v.Value.is_null() {
                None
            } else {
                Some(View(v, self.1))
            }
        }
        pub fn read(&self) -> Option<View> {
            self.map(FILE_MAP_READ)
        }
    }
    impl View {
        pub fn bytes(&self) -> &[u8] {
            unsafe { std::slice::from_raw_parts(self.0.Value.cast(), self.1) }
        }
    }
    impl Drop for View {
        fn drop(&mut self) {
            unsafe {
                UnmapViewOfFile(self.0);
            }
        }
    }
}
#[derive(Debug)]
struct Payload {
    bytes: Vec<u8>,
    length: usize,
    png: bool,
    sample: [u8; 16],
    #[cfg(windows)]
    section: Option<mapped::Section>,
}
impl Payload {
    fn sample_parts(header: &[u8], data: &[u8]) -> [u8; 16] {
        let length = header.len() + data.len();
        std::array::from_fn(|i| {
            let at = i * (length - 1) / 15;
            if at < header.len() {
                header[at]
            } else {
                data[at - header.len()]
            }
        })
    }
    fn new(data: Vec<u8>) -> Self {
        Self::from_parts(&[], std::borrow::Cow::Owned(data))
    }
    fn from_parts(header: &[u8], data: std::borrow::Cow<'_, [u8]>) -> Self {
        let length = header.len() + data.len();
        let sample = Self::sample_parts(header, &data);
        #[cfg(windows)]
        // Unmap medium-sized clipboard buffers too when no view is active.
        if length >= 64 * 1024 {
            if let Some(section) = mapped::Section::new(header, &data) {
                return Self {
                    bytes: Vec::new(),
                    png: false,
                    length,
                    sample,
                    section: Some(section),
                };
            }
        }
        let bytes = if header.is_empty() {
            data.into_owned()
        } else {
            let mut all = Vec::with_capacity(length);
            all.extend_from_slice(header);
            all.extend_from_slice(&data);
            all
        };
        Self {
            bytes,
            png: false,
            length,
            sample,
            #[cfg(windows)]
            section: None,
        }
    }
    fn len(&self) -> usize {
        self.length
    }
    fn read<R>(&self, f: impl FnOnce(&[u8]) -> R) -> Option<R> {
        if self.png {
            return self.stored(|b| {
                decode_png(b, self.length)
                    .filter(|d| d.len() == self.length)
                    .map(|d| f(&d))
            })?;
        }
        self.stored(f)
    }
    fn stored<R>(&self, f: impl FnOnce(&[u8]) -> R) -> Option<R> {
        #[cfg(windows)]
        if let Some(s) = &self.section {
            return Some(f(s.read()?.bytes()));
        }
        Some(f(&self.bytes))
    }
}
impl PartialEq for Payload {
    fn eq(&self, other: &Self) -> bool {
        if std::ptr::eq(self, other) {
            return true;
        }
        if self.length != other.length {
            return false;
        }
        if self.png
            && other.png
            && self.sample == other.sample
            && self.stored(|a| other.stored(|b| a == b)) == Some(Some(true))
        {
            return true;
        }
        if !self.png && !other.png && self.sample != other.sample {
            return false;
        }
        self.read(|a| other.read(|b| a == b)) == Some(Some(true))
    }
}
#[cfg(test)]
#[test]
fn payload_reopens_and_checks_full_content() {
    let mut b = vec![7; 512 * 1024];
    let p = Payload::new(b.clone());
    #[cfg(windows)]
    assert!(p.section.is_some());
    for _ in 0..3 {
        assert_eq!(p.read(|data| data == &b[..]), Some(true));
    }
    b[1] = 8;
    assert_ne!(p, Payload::new(b));
}
