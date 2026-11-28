// src/cli/chacha20/chacha20_decryption_file_impl.rs

use std::fs::File;
use std::path::{PathBuf, Path};
use std::io::{BufReader, BufRead};
use crate::cli::err::io_err::IOError;
use crate::cli::err::chacha20_err::ChaCha20Error;
use chacha20poly1305::Nonce;
use crate::cli::chacha20::chacha20_types::identify_chacha20_type;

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
        let key = self.load_key(&self.chacha20_key_file)?;

        for file in &self.files {
            let encrypted_file = File::open(file)
                .map_err(|_| IOError::FailedToOpenFile)?;
            let buf_reader = BufReader::new(encrypted_file);

            for line in buf_reader.lines() {
                let line = line.map_err(|_| IOError::FailedToReadLines)?;

                let raw_bytes = hex::decode(&line)
                    .map_err(|_| ChaCha20Error::FailedToDecrypt)?;

                if raw_bytes.len() < 28 {
                    return Err(ChaCha20Error::FailedToDecrypt.into());
                }

                let (nonce_bytes, encrypted_payload) = raw_bytes.split_at(12);
                let chacha20_type = identify_chacha20_type(&key, nonce_bytes, encrypted_payload)
                    .ok_or(ChaCha20Error::FailedToFigureOutChaCha20Type)?;

                let nonce = Nonce::try_from(nonce_bytes)
                    .map_err(|_| ChaCha20Error::FailedToGenerateNonce)?;
                let decrypted_bytes = chacha20_type.decrypt(&key, &nonce, encrypted_payload)
                    .map_err(|_| ChaCha20Error::FailedToDecrypt)?;
                let result = String::from_utf8(decrypted_bytes)
                    .map_err(|_| ChaCha20Error::FailedToDecrypt)?;

                if !self.no_verbose {
                    println!("Original: {}", line);
                    println!("Result: {}", result);
                } else {
                    println!("{}", result);
                }
            }
        }

        Ok(())
    }
}