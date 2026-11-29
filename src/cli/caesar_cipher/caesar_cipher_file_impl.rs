// src/cli/caesar_cipher/caesar_cipher_file_impl.rs

use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq)]
pub struct CaesarCipherFileImpl {
    files: Vec<PathBuf>,
    shift: i16,
    no_verbose: bool,
}

impl CaesarCipherFileImpl {
    pub fn new(files: Vec<PathBuf>, shift: i16, no_verbose: bool) -> Self {
        Self { files, shift, no_verbose }
    }

    pub fn execute(&self) -> anyhow::Result<()> {
        Ok(())
    }
}