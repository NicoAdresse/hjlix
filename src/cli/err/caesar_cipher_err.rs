// src/cli/err/caesar_cipher_err.rs

#[derive(Debug, Clone, PartialEq)]
pub enum CaesarCipherError {
    InvalidShift,
}

impl std::error::Error for CaesarCipherError {}
impl std::fmt::Display for CaesarCipherError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}