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
        pub fn new(bytes: &[u8]) -> Option<Self> {
            unsafe {
                let handle = CreateFileMappingW(
                    INVALID_HANDLE_VALUE,
                    null(),
                    PAGE_READWRITE,
                    0,
                    bytes.len() as u32,
                    null(),
                );
                if handle.is_null() {
                    return None;
                }
                let section = Self(OwnedHandle::from_raw_handle(handle), bytes.len());
                let view = section.map(FILE_MAP_WRITE)?;
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), view.0.Value.cast(), bytes.len());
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
    sample: [u8; 16],
    #[cfg(windows)]
    section: Option<mapped::Section>,
}
impl Payload {
    fn new(data: Vec<u8>) -> Self {
        let length = data.len();
        let sample = std::array::from_fn(|i| data[i * (length - 1) / 15]);
        #[cfg(windows)]
        if length >= 256 * 1024 {
            if let Some(section) = mapped::Section::new(&data) {
                return Self {
                    bytes: Vec::new(),
                    length,
                    sample,
                    section: Some(section),
                };
            }
        }
        Self {
            bytes: data,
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
        #[cfg(windows)]
        if let Some(s) = &self.section {
            return Some(f(s.read()?.bytes()));
        }
        Some(f(&self.bytes))
    }
}
impl PartialEq for Payload {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
            || (self.length == other.length
                && self.sample == other.sample
                && self.read(|a| other.read(|b| a == b)) == Some(Some(true)))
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
