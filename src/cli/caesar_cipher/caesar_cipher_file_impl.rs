// src/cli/caesar_cipher/caesar_cipher_file_impl.rs

use std::fs::File;
use std::path::PathBuf;
use std::io::{BufReader, BufRead};
use crate::cli::err::io_err::IOError;
use crate::cli::err::caesar_cipher_err::CaesarCipherError;
use caesar_cipher_enc_dec::caesar_cipher::encrypt_safe;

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
        for file in &self.files {
            let file = File::open(file)
                .map_err(|_| IOError::FailedToOpenFile)?;
            let buf_reader = BufReader::new(file);

            for line in buf_reader.lines() {
                let line = line.map_err(|_| IOError::FailedToReadLines)?;
                let result = encrypt_safe(&line, self.shift)
                    .map_err(|_| CaesarCipherError::InvalidShift)?;

                if !self.no_verbose {
                    println!("Original: {}", line);
                    println!("Result: {}", result);
                } else {
                    println!("Result: {}", result);
                }
            }
        }

        Ok(())
    }
}