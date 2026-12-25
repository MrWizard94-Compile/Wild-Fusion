//! Cross-OS deterministic canonical digest helpers (ENG-REPRO-001).
//! Uses explicit length-prefixed UTF-8 and little-endian integer encoding over SHA-256.

use sha2::{Digest, Sha256};

#[derive(Default)]
pub struct CanonicalHasher {
    hasher: Sha256,
}

impl CanonicalHasher {
    pub fn new(domain_tag: &str) -> Self {
        let mut s = Self {
            hasher: Sha256::new(),
        };
        s.write_str(domain_tag);
        s
    }

    pub fn write_str(&mut self, value: &str) {
        let bytes = value.as_bytes();
        self.hasher.update((bytes.len() as u64).to_le_bytes());
        self.hasher.update(bytes);
    }

    pub fn write_u64(&mut self, value: u64) {
        self.hasher.update(value.to_le_bytes());
    }

    pub fn write_i64(&mut self, value: i64) {
        self.hasher.update(value.to_le_bytes());
    }

    pub fn write_i32(&mut self, value: i32) {
        self.hasher.update(value.to_le_bytes());
    }

    pub fn write_u32(&mut self, value: u32) {
        self.hasher.update(value.to_le_bytes());
    }

    pub fn write_bool(&mut self, value: bool) {
        self.hasher.update([u8::from(value)]);
    }

    pub fn finalize_hex(self) -> String {
        let digest = self.hasher.finalize();
        let mut out = String::with_capacity(64);
        for b in digest {
            use std::fmt::Write;
            let _ = write!(&mut out, "{:02x}", b);
        }
        out
    }
}
