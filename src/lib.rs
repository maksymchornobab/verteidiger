use secrecy::{DebugSecret, Secret, Zeroize};

#[derive(Zeroize)]
#[zeroize(drop)]
struct RawSeed([u8; 32]);

// Ховаємо ключ від випадкового логування
impl DebugSecret for RawSeed {}

pub struct SecureSeed(Secret<RawSeed>);

impl SecureSeed {
    pub fn new(bytes: [u8; 32]) -> Self {
        Self(Secret::new(RawSeed(bytes)))
    }

    pub fn use_seed<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&[u8; 32]) -> R,
    {
        use secrecy::ExposeSecret;
        let raw_secret = self.0.expose_secret();
        f(&raw_secret.0)
    }
}