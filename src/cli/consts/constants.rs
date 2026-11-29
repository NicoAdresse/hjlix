// src/cli/consts/constants.rs

// Key File Names
pub const FILE_NAME_AES_GCM_KEY: &str = ".aes_key";
pub const FILE_NAME_CHACHA20_KEY: &str = ".chacha20_key";

// SHA
pub const SHA_STR_HELP: &str = "Your strings come here and will go through a SHA algorithm.";
pub const SHA_FILE_HELP: &str = "Enter your filenames here and its contents will get processed inside a SHA algorithm.";
pub const SHA_TYPE_HELP: &str = "The SHA algorithm you pick.";

// AESGCM
pub const AESGCM_KEY_GEN_HELP: &str = "Saves your AES-Key in a file calleed '.aes_key'. DO NOT COMMIT THIS ON GITHUB OR ANY OTHER PLATFORM.";
pub const AESGCM_STR_HELP: &str = "Your strings come here and will go through an AES-GCM algorithm.";
pub const AESGCM_FILE_HELP: &str = "Enter your filenames here and its contents will get processed inside a AES-GCM algorithm.";
pub const AESGCM_TYPE_HELP: &str = "The AES-GCM algorithm you pick.";
pub const AESGCM_KEYFILE_HELP: &str = "Use '.aes_key' to decrypt the AES-GCM encryption.";

// Base64
pub const BASE64_TYPE_HELP: &str = "The Base64 algorithm you pick.";

// ChaCha20
pub const CHACHA20_KEY_GEN_HELP: &str = "Saves your ChaCha20-Key in a file calleed '.chacha20_key'. DO NOT COMMIT THIS ON GITHUB OR ANY OTHER PLATFORM.";
pub const CHACHA20_TYPES_HELP: &str = "The ChaCha20 algorithm you pick.";
pub const CHACHA20_KEYFILE_HELP: &str = "Use '.chacha20_key' to decrypt the ChaCha20 encryption.";

// CaesarCipher
pub const CAESARCIPHER_SHIFT_HELP: &str = "You can only shift in this range: -25 to 25. The shift will change the value of the result.";

// Misc
pub const NO_VERBOSE_HELP: &str = "Silence extra commentary.";