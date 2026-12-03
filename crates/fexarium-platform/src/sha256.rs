//! SHA-256 with BCrypt, fed block by block.

use windows::Win32::Security::Cryptography::{
    BCryptCreateHash, BCryptDestroyHash, BCryptFinishHash, BCryptHashData, BCRYPT_HASH_HANDLE,
    BCRYPT_SHA256_ALG_HANDLE,
};

/// A running hash, destroyed once.
pub struct Sha256(BCRYPT_HASH_HANDLE);

impl Sha256 {
    pub fn new() -> Result<Self, String> {
        let mut hash = BCRYPT_HASH_HANDLE::default();
        // SAFETY: the pseudo handle of SHA-256 needs no opening; BCrypt owns the object.
        unsafe { BCryptCreateHash(BCRYPT_SHA256_ALG_HANDLE, &mut hash, None, None, 0) }
            .ok()
            .map_err(|e| format!("BCryptCreateHash: {e}"))?;
        Ok(Self(hash))
    }

    pub fn add(&mut self, data: &[u8]) -> Result<(), String> {
        // SAFETY: the hash is open and the slice carries its own length.
        unsafe { BCryptHashData(self.0, data, 0) }
            .ok()
            .map_err(|e| format!("BCryptHashData: {e}"))
    }

    pub fn finish(self) -> Result<[u8; 32], String> {
        let mut digest = [0u8; 32];
        // SAFETY: SHA-256 writes exactly the 32 bytes of `digest`.
        unsafe { BCryptFinishHash(self.0, &mut digest, 0) }
            .ok()
            .map_err(|e| format!("BCryptFinishHash: {e}"))?;
        Ok(digest)
    }
}

impl Drop for Sha256 {
    fn drop(&mut self) {
        // SAFETY: the handle came from BCryptCreateHash and is destroyed only here.
        let _ = unsafe { BCryptDestroyHash(self.0) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(data: &[u8]) -> String {
        let mut hash = Sha256::new().unwrap();
        hash.add(data).unwrap();
        hash.finish()
            .unwrap()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    #[test]
    fn sha256_of_abc_is_the_standard_one() {
        assert_eq!(
            hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }
}
