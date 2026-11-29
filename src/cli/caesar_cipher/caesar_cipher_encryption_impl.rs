// src/cli/caesar_cipher/caesar_cipher_encryption_impl.rs

#[derive(Debug, Clone, PartialEq)]
pub struct CaesarCipherEncryptionImpl {
    strings: Vec<String>,
    shift: i16,
    no_verbose: bool,
}

impl CaesarCipherEncryptionImpl {
    pub fn new(strings: Vec<String>, shift: i16, no_verbose: bool) -> Self {
        Self { strings, shift, no_verbose }
    }

    pub fn execute(&self) -> anyhow::Result<()> {
        Ok(())
    }
}