use sha2::{Digest, Sha256};

use chacha20poly1305::{
    ChaCha20Poly1305, KeyInit, Nonce,
    aead::{Aead, Generate},
};

/// get_hash takes a password / pin as &str and return it as u8 array, with a length of 32 bytes
pub fn get_hash(data: &str) -> [u8; 32] {
    Sha256::digest(data).into()
}

/// encrypt takes the given data and key, and return a in ChaChaPoly1305 encrypted u8 array
pub fn encrypt(data: &[u8], key: &[u8; 32]) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let cipher = ChaCha20Poly1305::new(key.into());
    let nonce = Nonce::generate();

    let enc_data: Vec<u8> = cipher.encrypt(&nonce, data)?;

    Ok([nonce.as_slice(), enc_data.as_slice()].concat())
}

/*
pub fn decrypt(data: Vec<u8>, key: &[u8; 32]) -> Vec<u8>{

}
*/

#[cfg(test)]
mod testing {
    use super::*;

    const HEX_TEST: &str = "532eaabd9574880dbf76b9b8cc00832c20a6ec113d682299550d7a6e0f345e25";

    #[test]
    fn test_hash() {
        let test_hash: String = get_hash("Test")
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect();
        assert_eq!(HEX_TEST, test_hash);
    }

    // test_crypt checks encryption and will also decryption
    // TODO: implemention of decrypt() actually not done, need to write a test later
    #[test]
    fn test_crypt() {
        let msg = "Hallo Welt";
        let key = get_hash("Test");
        let msg_enc = encrypt(msg.as_bytes(), &key).unwrap();
        assert!(msg_enc != msg.as_bytes());
        assert!(&msg_enc[12..] != msg.as_bytes());
    }
}
