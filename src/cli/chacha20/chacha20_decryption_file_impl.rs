// src/cli/chacha20/chacha20_decryption_file_impl.rs

use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq)]
pub struct ChaCha20DecryptionFileImpl {
    files: Vec<PathBuf>,
    chacha20_key_file: PathBuf,
    no_verbose: bool,
}

impl ChaCha20DecryptionFileImpl {
    pub fn new(files: Vec<PathBuf>, chacha20_key_file: PathBuf, no_verbose: bool) -> Self {
        Self { files, chacha20_key_file, no_verbose }
    }
}