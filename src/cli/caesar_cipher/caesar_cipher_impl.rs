// src/cli/caesar_cipher/caesar_cipher_encryption_impl.rs

use caesar_cipher_enc_dec::caesar_cipher::encrypt_safe;
use crate::cli::err::caesar_cipher_err::CaesarCipherError;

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
        for string in &self.strings {
            let result = encrypt_safe(string, self.shift)
                .map_err(|_| CaesarCipherError::InvalidShift)?;

            if !self.no_verbose {
                println!("Original: {}", string);
                println!("Result: {}", result);
            } else {
                println!("{}", result);
            }
        }

        Ok(())
    }
}