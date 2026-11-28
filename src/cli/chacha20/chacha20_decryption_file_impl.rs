// src/cli/chacha20/chacha20_decryption_file_impl.rs

use std::path::{PathBuf, Path};
use crate::cli::err::io_err::IOError;
use crate::cli::err::chacha20_err::ChaCha20Error;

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

    fn load_key(&self, path: impl AsRef<Path>) -> anyhow::Result<Vec<u8>> {
        let key = std::fs::read(path)
            .map_err(|_| IOError::FailedToReadFile)?;

        if key.len() != 32 {
            return Err(ChaCha20Error::InvalidKeyLength.into());
        }

        Ok(key)
    }

    pub fn execute(&self) -> anyhow::Result<()> {
        Ok(())
    }
}